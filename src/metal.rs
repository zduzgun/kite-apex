//! Batch-one MPSGraph back end for the exact three ONNX digests checked in cnn.rs.
//! Parse the graphs in memory. The C bridge only retains its own Metal objects.
use crate::cnn::positive_probability;
use anyhow::{ensure, Context, Result};
use serde_json::json;
use std::{
    ffi::{c_char, c_void, CStr},
    io::Cursor,
    ptr::NonNull,
};
use tract_onnx::prelude::Framework;

extern "C" {
    fn kite_metal_new(
        json: *const u8,
        size: usize,
        data: *const u8,
        len: usize,
        msg: *mut c_char,
        cap: usize,
    ) -> *mut c_void;
    fn kite_metal_run(
        ptr: *mut c_void,
        grid: *const f32,
        len: usize,
        output: *mut f32,
        msg: *mut c_char,
        cap: usize,
    ) -> i32;
    fn kite_metal_free(ptr: *mut c_void);
}

fn message(buf: &[c_char]) -> String {
    // The C bridge writes with snprintf, and all buffers start zero-initialized.
    unsafe { CStr::from_ptr(buf.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

fn recipe(onnx: &[u8], data: &mut Vec<u8>) -> Result<serde_json::Value> {
    let model = tract_onnx::onnx().proto_model_for_read(&mut Cursor::new(onnx))?;
    let graph = model.graph.context("missing ONNX graph")?;
    let mut weights = Vec::new();
    for w in graph.initializer {
        ensure!(
            w.data_type == 1 && w.dims.iter().product::<i64>() * 4 == w.raw_data.len() as i64,
            "unexpected constant type for {}",
            w.name
        );
        weights.push(
            json!({"name": w.name, "shape": w.dims, "start": data.len(), "size": w.raw_data.len()}),
        );
        data.extend_from_slice(&w.raw_data);
    }
    let mut nodes = Vec::new();
    for n in graph.node {
        // The only Constants are the static shapes for flatten and squeeze.
        let attr = |key: &str| {
            n.attribute
                .iter()
                .find(|a| a.name == key)
                .context("missing ONNX attribute")
        };
        let mut node = json!({"op": n.op_type, "inputs": n.input, "out": n.output[0]});
        match n.op_type.as_str() {
            "Constant" => continue,
            "Conv" => {
                let pads = &attr("pads")?.ints;
                ensure!(
                    pads.len() == 6
                        && pads.iter().all(|p| *p == pads[0])
                        && attr("strides")?.ints == [1, 1, 1]
                        && attr("dilations")?.ints == [1, 1, 1]
                        && attr("group")?.i == 1
                        && n.input.len() == 3,
                    "unsupported convolution"
                );
                node["pad"] = json!(pads[0]);
            }
            "BatchNormalization" => {
                ensure!(
                    n.input.len() == 5 && attr("training_mode")?.i == 0,
                    "unsupported normalization"
                );
                node["epsilon"] = json!(attr("epsilon")?.f);
            }
            "AveragePool" | "MaxPool" => {
                let k = &attr("kernel_shape")?.ints;
                ensure!(
                    k.len() == 3
                        && k.iter().all(|p| *p == k[0])
                        && k == &attr("strides")?.ints
                        && attr("pads")?.ints == [0; 6],
                    "unsupported pooling parameters"
                );
                node["width"] = json!(k[0]);
            }
            "Concat" => ensure!(
                n.input.len() >= 2 && attr("axis")?.i == 1,
                "unsupported concat"
            ),
            "Gemm" => ensure!(
                attr("transB")?.i == 1 && attr("alpha")?.f == 1. && attr("beta")?.f == 1.,
                "unsupported GEMM"
            ),
            "Relu" | "Reshape" | "Squeeze" => (),
            op => anyhow::bail!("unsupported Metal operation {op}"),
        }
        nodes.push(node);
    }
    Ok(json!({"nodes": nodes, "weights": weights}))
}

pub(crate) struct Models {
    handle: NonNull<c_void>,
    pub(crate) gpu: String,
}
impl Models {
    pub(crate) fn load(weights: [&[u8]; 3]) -> Result<Self> {
        let mut data = Vec::new();
        let graphs = weights
            .into_iter()
            .map(|w| recipe(w, &mut data))
            .collect::<Result<Vec<_>>>()?;
        let encoded = serde_json::to_vec(&graphs)?;
        let mut msg = [0; 1024];
        // The bridge copies constants and JSON synchronously. Drop releases the retained object.
        let ptr = unsafe {
            kite_metal_new(
                encoded.as_ptr(),
                encoded.len(),
                data.as_ptr(),
                data.len(),
                msg.as_mut_ptr(),
                msg.len(),
            )
        };
        let handle = NonNull::new(ptr)
            .with_context(|| format!("Metal initialization failed: {}", message(&msg)))?;
        Ok(Self {
            handle,
            gpu: message(&msg),
        })
    }
    pub(crate) fn score(&mut self, grid: &[f32]) -> Result<([f32; 3], [f32; 3])> {
        let mut msg = [0; 1024];
        let mut out = [f32::NAN; 9];
        // The graph checks input length and output shape [3,3]. Calls are exclusive and synchronous.
        let ok = unsafe {
            kite_metal_run(
                self.handle.as_ptr(),
                grid.as_ptr(),
                grid.len(),
                out.as_mut_ptr(),
                msg.as_mut_ptr(),
                msg.len(),
            )
        };
        ensure!(ok == 1, "Metal inference failed: {}", message(&msg));
        ensure!(out.iter().all(|v| v.is_finite()), "nonfinite Metal result");
        let mut scores = [0.; 3];
        let mut affinities = [0.; 3];
        for (i, row) in out.chunks_exact(3).enumerate() {
            scores[i] = positive_probability(row[0], row[1])?;
            affinities[i] = row[2];
        }
        Ok((scores, affinities))
    }
}
impl Drop for Models {
    fn drop(&mut self) {
        unsafe { kite_metal_free(self.handle.as_ptr()) }
    }
}
