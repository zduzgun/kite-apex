//! Run the learned fixed-pose pipeline on previously featurized, unscored inputs.
use ort::execution_providers::{CPUExecutionProvider, CUDAExecutionProvider};
use ort::session::Session;
use ort::value::{DynValue, Tensor};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

type Values = BTreeMap<String, DynValue>;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
struct Input {
    shape: Vec<usize>,
    dtype: String,
}

fn load_inputs(dir: &Path) -> Result<Values> {
    let info: BTreeMap<String, Input> =
        serde_json::from_slice(&fs::read(dir.join("inputs.json"))?)?;
    let mut values = Values::new();
    for (key, info) in info {
        if key
            .split('.')
            .any(|s| s.is_empty() || !s.chars().all(|x| x == '_' || x.is_ascii_alphanumeric()))
        {
            return Err("invalid tensor name".into());
        }
        let data = fs::read(dir.join(format!("{key}.bin")))?;
        let count = info
            .shape
            .iter()
            .try_fold(1usize, |n, d| n.checked_mul(*d))
            .ok_or("shape overflow")?;
        let t = match info.dtype.as_str() {
            "float16" if count.checked_mul(2) == Some(data.len()) => {
                let v: Vec<_> = data
                    .chunks_exact(2)
                    .map(|c| half::f16::from_le_bytes(c.try_into().unwrap()))
                    .collect();
                Tensor::from_array((info.shape, v))?.into_dyn()
            }
            "float32" if count.checked_mul(4) == Some(data.len()) => {
                let v: Vec<_> = data
                    .chunks_exact(4)
                    .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
                    .collect();
                Tensor::from_array((info.shape, v))?.into_dyn()
            }
            "int64" if count.checked_mul(8) == Some(data.len()) => {
                let v: Vec<_> = data
                    .chunks_exact(8)
                    .map(|c| i64::from_le_bytes(c.try_into().unwrap()))
                    .collect();
                Tensor::from_array((info.shape, v))?.into_dyn()
            }
            "bool" if count == data.len() && data.iter().all(|v| *v < 2) => {
                Tensor::from_array((info.shape, data.iter().map(|v| *v == 1).collect::<Vec<_>>()))?
                    .into_dyn()
            }
            _ => return Err(format!("invalid type or length for {key}").into()),
        };
        values.insert(key, t);
    }
    Ok(values)
}

fn evaluate(session: &mut Session, values: &mut Values, weights: &Values) -> Result<()> {
    let mut feed = Vec::new();
    for input in &session.inputs {
        feed.push((
            input.name.clone(),
            values
                .get(&input.name)
                .or_else(|| weights.get(&input.name))
                .ok_or_else(|| format!("missing {}", input.name))?,
        ));
    }
    let outputs = session.run(feed)?;
    let mut updates = Vec::new();
    for (name, value) in outputs {
        let key = name
            .strip_prefix("result_")
            .ok_or("invalid graph output")?
            .to_owned();
        updates.push((key, value));
    }
    values.extend(updates);
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 3 {
        return Err("usage: kite-affinity-ort-pilot GRAPHS FEATURES cpu|cuda".into());
    }
    let graphs = Path::new(&args[0]);
    let cuda = match args[2].to_str() {
        Some("cpu") => false,
        Some("cuda") => true,
        _ => return Err("unknown device".into()),
    };
    let load = |name: &str| -> Result<Session> {
        let mut b = Session::builder()?
            .with_intra_threads(3)?
            .with_inter_threads(1)?
            .with_memory_pattern(false)?
            .with_config_entry("session.intra_op.allow_spinning", "0")?;
        if cuda {
            b = b.with_execution_providers([CUDAExecutionProvider::default()
                .with_tf32(false)
                .with_arena_extend_strategy(
                    ort::execution_providers::ArenaExtendStrategy::SameAsRequested,
                )
                .build()
                .error_on_failure()])?;
        } else {
            b = b.with_execution_providers([CPUExecutionProvider::default()
                .with_arena_allocator(false)
                .build()])?;
        }
        Ok(b.commit_from_file(graphs.join(format!("{name}.onnx")))?)
    };
    let mut vals = load_inputs(Path::new(&args[1]))?;
    let mut init = load("init")?;
    let mut cycle = load("cycle")?;
    let mut stack = load("stack")?;
    let weights = (0..64)
        .step_by(4)
        .map(|i| load_inputs(&graphs.join(format!("weights{i:02}"))))
        .collect::<Result<Vec<_>>>()?;
    let mut end = load("end")?;
    let start = Instant::now();
    let empty = Values::new();
    evaluate(&mut init, &mut vals, &empty)?;
    for i in 0..6 {
        evaluate(&mut cycle, &mut vals, &empty)?;
        for layer_weights in &weights {
            evaluate(&mut stack, &mut vals, layer_weights)?;
        }
        eprintln!("recycle pass {} complete", i + 1);
    }
    evaluate(&mut end, &mut vals, &empty)?;
    let scalar = |key: &str| -> Result<f32> {
        let (_, x) = vals[key].try_extract_tensor::<f32>()?;
        if x.len() != 1 || !x[0].is_finite() {
            return Err("non-finite or non-scalar prediction".into());
        }
        Ok(x[0])
    };
    let first = scalar("head1")?;
    let second = scalar("head2")?;
    println!(
        "{}",
        serde_json::json!({"head1":first,"head2":second,"mean":(first+second)/2.0,"native_forward_s":start.elapsed().as_secs_f64()})
    );
    Ok(())
}
