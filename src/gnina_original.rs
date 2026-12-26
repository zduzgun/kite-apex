//! Original GNINA v1.3.3 pose pipeline with the three embedded CNNs (isolated, DEV parity work).
//!
//! The original workflow keeps the ligand exactly as supplied (explicit hydrogens, V2000 or V3000
//! coordinates at full precision) up to the CNN input, refines the whole merged pool, scores every
//! refined candidate with the three models from the in-memory `f32` coordinates, sorts by the model
//! mean, removes 1 A duplicates with the out-of-box candidates still taking part, and keeps nine.
//!
//! `pipeline` is the reusable core (what an Apex GNINA arm needs); `run` wraps it for the
//! `kite3 gnina-original` command and writes the evidence files.
use crate::{cnn::CpuEnsemble, parity::MODELS, raw};
use kite3_sdf_typing::{parse_sdf, Ligand};
use std::{fmt::Write as _, fs, path::Path, time::Instant};

pub(crate) const SEED: u32 = 20261201;
/// Capacity of the merged pool, GNINA `--num_mc_saved 50`.
const POOL_MODES: usize = 50;
/// `--min_rmsd_filter` default of GNINA.
pub(crate) const MIN_RMSD: f32 = 1.0;
/// `--num_modes` default of GNINA.
pub(crate) const MODES: usize = 9;

/// Everything the original workflow produces for one ligand.
pub(crate) struct Pool {
    /// Parsed input ligand (explicit hydrogens kept), the template for pose SDF records.
    pub template: Ligand,
    /// Refined candidates in merged-pool order. Out-of-box candidates are kept (`valid() == false`).
    pub refined: Vec<gnina_cpu::Refined>,
    /// Per candidate: the three model scores in `MODELS` order.
    pub scores: Vec<[f32; 3]>,
    /// Per candidate: mean of the three model scores.
    pub ensemble: Vec<f32>,
    /// Indices of the poses GNINA writes, in output order (CNN score descending).
    pub selected: Vec<usize>,
    /// All candidate indices sorted by CNN score, descending.
    pub cnn_order: Vec<usize>,
    pub diagnostics: serde_json::Value,
    /// `"pdbqt"` or `"pdb"`: where the CNN receptor atoms were typed from.
    pub typing: &'static str,
    pub search_seconds: f64,
    pub cnn_seconds: f64,
    pub cnn_pose_workers: usize,
    pub cnn_device: &'static str,
}

/// Search, refine, CNN-score and select. `ligand` keeps its explicit hydrogens. The CNN receptor is typed
/// from the PDBQT (as original GNINA does) unless `cnn_receptor_pdb` asks for the native PDB preparation route.
pub(crate) fn pipeline(
    receptor_pdbqt: &Path,
    cnn_receptor_pdb: Option<&Path>,
    ligand: &Path,
    bounds: &Path,
) -> Result<Pool, String> {
    pipeline_with_seed(receptor_pdbqt, cnn_receptor_pdb, ligand, bounds, SEED, 4, None, false)
}

pub(crate) fn pipeline_with_seed(
    receptor_pdbqt: &Path,
    cnn_receptor_pdb: Option<&Path>,
    ligand: &Path,
    bounds: &Path,
    seed: u32,
    workers: usize,
    metal: Option<&mut (crate::cnn::Ensemble, Option<String>)>,
    allow_cpu_retry: bool,
) -> Result<Pool, String> {
    let ligand_text = raw::read_text(ligand)?;
    let mut parsed = parse_sdf(&ligand_text)?;
    if parsed.len() != 1 {
        return Err("gnina-original expects a single ligand record".into());
    }
    let raw_input = cnn_receptor_pdb == Some(receptor_pdbqt);
    let mut template = parsed.remove(0);
    let prep_started = Instant::now();
    #[cfg(feature="native-h-relax")]
    let mut polar_fit = None;
    if raw_input {
        #[cfg(feature="native-h-relax")]
        {
            let (prepared, gradient, trials) = template.relax_polar_h()?;
            template = prepared;
            polar_fit = Some((gradient,trials));
        }
        #[cfg(not(feature="native-h-relax"))]
        { template = template.with_search_hydrogens()?; }
    }
    let prep_seconds = prep_started.elapsed().as_secs_f64();
    let (receptor_atoms, typing) = match cnn_receptor_pdb {
        Some(pdb) if pdb == receptor_pdbqt => {
            let typed = kite3_pdb_typing::type_receptor_for_preselection(&raw::read_text(pdb)?)?;
            if typed.is_empty() {
                return Err("no receptor atoms available for GNINA preselection".into());
            }
            let atoms = typed.into_iter().map(|a| kite3_voxel::GridAtom {
                xyz: a.xyz, channel: a.channel, radius: a.radius,
            }).collect();
            (atoms, "pdb")
        }
        Some(pdb) => (raw::receptor_atoms(&raw::read_text(pdb)?)?, "pdb"),
        None => (raw::receptor_atoms_pdbqt(&raw::read_text(receptor_pdbqt)?)?, "pdbqt"),
    };

    let t_search = Instant::now();
    let gnina = if raw_input {
        let atoms = template.atoms.iter().map(|a| (a.element, a.xyz, a.charge)).collect::<Vec<_>>();
        let bonds = template.bonds.iter().map(|b| (b.a, b.b, b.order)).collect::<Vec<_>>();
        gnina_cpu::search_graph(receptor_pdbqt, &atoms, &bonds, bounds, seed, POOL_MODES, workers)
    } else {
        gnina_cpu::search_with_workers(receptor_pdbqt, ligand, bounds, seed, POOL_MODES, workers)
    }
        .map_err(|e| format!("gnina search failed: {e}"))?;
    let search_seconds = t_search.elapsed().as_secs_f64();
    let diagnostics: serde_json::Value =
        serde_json::from_str(&gnina.diagnostics).map_err(|e| e.to_string())?;

    let mut diagnostics=diagnostics;
    if let Some(map)=diagnostics.as_object_mut() {
        map.insert("template_seconds".into(),serde_json::json!(prep_seconds));
        #[cfg(feature="native-h-relax")]
        if let Some((gradient,trials))=polar_fit {
            map.insert("polar_h_fit".into(),serde_json::json!({
                "method":"mmff94-fixed-input-v1", "trials":trials,
                "residual":gradient, "evaluated":trials>0,
                "stationary":trials>0 && gradient<0.05
            }));
        }
    }
    let t_cnn = Instant::now();
    // Both backends see the original in-memory f32 coordinates, including
    // invalid poses. Never round-trip through SDF for GNINA preselection.
    let place = |index: usize| -> Result<Ligand, String> {
        let pose = &gnina.refined[index];
        let mut posed = template.clone();
        if pose.coordinates.len() != posed.atoms.len() {
            return Err(format!("candidate {index}: coordinate count {} != ligand atoms {}",
                pose.coordinates.len(), posed.atoms.len()));
        }
        for (atom, xyz) in posed.atoms.iter_mut().zip(&pose.coordinates) {
            atom.xyz = xyz.map(f64::from);
        }
        Ok(posed)
    };
    let cpu = || -> Result<Vec<[f32; 3]>, String> {
        let models = CpuEnsemble::load().map_err(|e| format!("{e:#}"))?;
        let mut scores = Vec::with_capacity(gnina.refined.len());
        raw::for_each_cpu_pose(&gnina.refined, &receptor_atoms, workers,
            |index, _, scratch| {
                scratch.evaluate(&place(index)?, false, |atoms, center, grid| {
                    models.score_atoms(atoms, center, grid)
                }).map(|(values, _)| values).map_err(|e| format!("candidate {index}: {e}"))
            },
            |values| scores.push(values),
        )?;
        Ok(scores)
    };
    let (scores, cnn_device) = if let Some((models, fallback)) = metal {
        let mut scratch = raw::PoseScratch::new(&receptor_atoms);
        let result = (0..gnina.refined.len()).map(|index| {
            scratch.evaluate(&place(index)?, false, |atoms, center, grid| {
                models.score_atoms(atoms, center, grid)
            }).map(|(values, _)| values).map_err(|e| format!("candidate {index}: {e}"))
        }).collect::<Result<Vec<_>, String>>();
        match result {
            Ok(scores) => (scores, "metal"),
            Err(e) if allow_cpu_retry => {
                eprintln!("Metal preselection failed. Repeating all candidates on CPU. {e}");
                *fallback = Some(e);
                *models = crate::cnn::Ensemble::load().map_err(|e| format!("{e:#}"))?;
                (cpu()?, "cpu")
            }
            Err(e) => return Err(e),
        }
    } else { (cpu()?, "cpu") };
    let cnn_pose_workers = if cnn_device == "cpu" {
        raw::cpu_pose_workers(workers, gnina.refined.len())
    } else { 0 };
    let cnn_seconds = t_cnn.elapsed().as_secs_f64();
    let ensemble: Vec<f32> = scores
        .iter()
        .map(|s| (s.iter().copied().map(f64::from).sum::<f64>() / 3.0) as f32)
        .collect();
    let selected = gnina_cpu::select_native(&gnina.refined, &ensemble, MIN_RMSD, MODES);
    // GNINA output order of the whole pool: CNN score descending, as `out_cont.sort` leaves it.
    let mut cnn_order: Vec<usize> = (0..ensemble.len()).collect();
    cnn_order.sort_by(|&a, &b| ensemble[b].total_cmp(&ensemble[a]));
    Ok(Pool {
        template,
        refined: gnina.refined,
        scores,
        ensemble,
        selected,
        cnn_order,
        diagnostics,
        typing,
        search_seconds,
        cnn_seconds,
        cnn_pose_workers,
        cnn_device,
    })
}

/// Plain V2000 writer for a pose of `ligand` (4 decimals, input atom order and bond table).
pub(crate) fn molblock(ligand: &Ligand, coords: &[[f32; 3]], title: &str, fields: &[(String, String)]) -> String {
    let mut s = String::new();
    writeln!(s, "{title}\n  KITE3_GNINA_ORIGINAL\n").unwrap();
    writeln!(
        s,
        "{:>3}{:>3}  0  0  0  0  0  0  0  0999 V2000",
        ligand.atoms.len(),
        ligand.bonds.len()
    )
    .unwrap();
    for (atom, xyz) in ligand.atoms.iter().zip(coords) {
        writeln!(
            s,
            "{:>10.4}{:>10.4}{:>10.4} {:<3} 0  0  0  0  0  0  0  0  0  0  0  0",
            xyz[0], xyz[1], xyz[2], atom.symbol
        )
        .unwrap();
    }
    for bond in &ligand.bonds {
        writeln!(s, "{:>3}{:>3}{:>3}  0  0  0  0", bond.a + 1, bond.b + 1, bond.order).unwrap();
    }
    let charged: Vec<_> = ligand.atoms.iter().enumerate().filter(|(_, a)| a.charge != 0).collect();
    for chunk in charged.chunks(8) {
        write!(s, "M  CHG{:>3}", chunk.len()).unwrap();
        for (i, a) in chunk {
            write!(s, " {:>3} {:>3}", i + 1, a.charge).unwrap();
        }
        s.push('\n');
    }
    s.push_str("M  END\n");
    for (name, value) in fields {
        writeln!(s, ">  <{name}>\n{value}\n").unwrap();
    }
    s.push_str("$$$$\n");
    s
}

fn field(name: &str, value: impl std::fmt::Display) -> (String, String) {
    (name.to_string(), value.to_string())
}

pub(crate) fn run(
    receptor_pdbqt: &Path,
    cnn_receptor_pdb: Option<&Path>,
    ligand: &Path,
    bounds: &Path,
    output: &Path,
) -> Result<(), String> {
    crate::require_new_output(output)?;
    let start = Instant::now();
    let v3000 = raw::read_text(ligand)?
        .lines()
        .nth(3)
        .is_some_and(|l| l.contains("V3000"));
    let pool = pipeline(receptor_pdbqt, cnn_receptor_pdb, ligand, bounds)?;
    let Pool { template, refined, scores, ensemble, selected, cnn_order, .. } = &pool;

    let candidates: Vec<_> = refined
        .iter()
        .enumerate()
        .map(|(i, pose)| {
            serde_json::json!({
                "index": i,
                "valid": pose.valid(),
                "energy": if pose.valid() { serde_json::json!(pose.energy) } else { serde_json::Value::Null },
                "intramolecular": pose.intra,
                "scores": scores[i],
                "ensemble": ensemble[i],
                "selected_rank": selected.iter().position(|&s| s == i).map(|r| r + 1),
                "coordinates": pose.coordinates,
            })
        })
        .collect();

    crate::write_output(output, |poses, run| {
        let mut sdf = String::new();
        for (rank, &i) in selected.iter().enumerate() {
            let pose = &refined[i];
            let mut fields = vec![
                field("minimizedAffinity", format!("{:.5}", pose.energy)),
                field("intramolEnergy", format!("{:.5}", pose.intra)),
                field("CNNscore", format!("{:.10}", ensemble[i])),
                field("POOL_INDEX", i),
            ];
            for (model, score) in MODELS.iter().zip(scores[i]) {
                fields.push(field(&format!("CNNscore_{model}"), format!("{score:.10}")));
            }
            sdf.push_str(&molblock(
                template,
                &pose.coordinates,
                &format!("GNINA_ORIGINAL_{}", rank + 1),
                &fields,
            ));
        }
        fs::write(poses, sdf).map_err(|e| e.to_string())?;
        let mut all = String::new();
        for &i in cnn_order {
            let pose = &refined[i];
            let fields = vec![
                field("POOL_INDEX", i),
                field("VALID", pose.valid()),
                field("minimizedAffinity", format!("{:.5}", pose.energy)),
                field("CNNscore", format!("{:.10}", ensemble[i])),
            ];
            all.push_str(&molblock(template, &pose.coordinates, &format!("POOL_{i}"), &fields));
        }
        fs::write(poses.with_file_name("refined_pool.sdf"), all).map_err(|e| e.to_string())?;
        let record = serde_json::json!({
            "status": "complete",
            "operation": "gnina-original",
            "models": MODELS,
            "seed": SEED,
            "ligand_format": if v3000 { "V3000" } else { "V2000" },
            "ligand_atoms": template.atoms.len(),
            "receptor_cnn_typing": pool.typing,
            "refined_candidates": refined.len(),
            "valid_candidates": refined.iter().filter(|p| p.valid()).count(),
            "selected": selected,
            "cnn_order": cnn_order,
            "gnina": pool.diagnostics,
            "search_seconds": pool.search_seconds,
            "cnn_seconds": pool.cnn_seconds,
            "cnn_pose_workers": pool.cnn_pose_workers,
            "elapsed_seconds": start.elapsed().as_secs_f64(),
            "candidates": candidates,
        });
        let json = serde_json::to_vec_pretty(&record).map_err(|e| e.to_string())?;
        fs::write(run, json).map_err(|e| e.to_string())
    })?;
    println!(
        "{} candidates refined, {} selected, written to {}",
        refined.len(),
        selected.len(),
        output.display()
    );
    Ok(())
}
