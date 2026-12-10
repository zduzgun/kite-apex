//! Replay only the two regression readouts from pooled, per-head embeddings.
use half::f16;
use std::error::Error;
use std::fs;
use std::io::{Cursor, Read};

const WEIGHTS: &[u8] = include_bytes!(env!("KITE_POOLED_WEIGHTS"));
const WIDTHS: [usize; 6] = [128, 128, 384, 384, 384, 1];

fn weight(reader: &mut Cursor<&[u8]>) -> std::io::Result<f32> {
    let mut bytes = [0; 2];
    reader.read_exact(&mut bytes)?;
    Ok(f16::from_le_bytes(bytes).to_f32())
}

fn regression(reader: &mut Cursor<&[u8]>, mut inputs: Vec<f32>) -> Result<f32, Box<dyn Error>> {
    if inputs.len() != WIDTHS[0] || !inputs.iter().all(|x| x.is_finite()) {
        return Err("each head needs 128 finite pooled features".into());
    }
    for &outputs in &WIDTHS[1..] {
        let mut layer = vec![0.0; outputs];
        for output in &mut layer {
            for input in &inputs {
                *output += input * weight(reader)?;
            }
        }
        for output in &mut layer {
            *output += weight(reader)?;
            if outputs > 1 {
                *output = output.max(0.0);
            }
        }
        inputs = layer;
    }
    Ok(inputs[0])
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected a pooled embedding JSON file")?;
    let [first, second]: [Vec<f32>; 2] = serde_json::from_slice(&fs::read(path)?)?;
    let payload = WEIGHTS
        .strip_prefix(b"KITEH01\0")
        .ok_or("invalid head weights")?;
    let mut reader = Cursor::new(payload);
    let head1 = regression(&mut reader, first)?;
    let head2 = regression(&mut reader, second)?;
    if reader.position() != payload.len() as u64 {
        return Err("trailing bytes in head weights".into());
    }
    println!(
        "{}",
        serde_json::json!({"head1": head1, "head2": head2, "mean": (head1 + head2) / 2.0})
    );
    Ok(())
}
