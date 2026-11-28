# Archived example plot review

These exploratory plots accompany a single example run. The [README](../../../README.md) links to the interactive 8A9O gallery.

All three designs use the same nine exported 5V8O / 8ZM poses from the KITE Apex 1.0.0-alpha.3 Hop CPU run. The [recorded results](5v8o-hop-cpu-results.csv) include scores from each CNN and the ensemble. The mean of the three CNN pose scores sets the pose rank. The affinity column reports predicted pK. The Windows x86-64 and Ubuntu 24.04 WSL x86-64 runs produced byte-identical results CSV, pose SDF and Top1 PDB files for this fixture.

| Design | What it shows | Review at 340 px |
| --- | --- | --- |
| Claude Opus 5.5 High | Two aligned dot plots with the pose score and predicted pK for every rank. | The separate axes and larger labels make the two scores easy to read. |
| Gemini 4 Carbon High | Pose-score lollipops and connected pK points highlight changes between adjacent ranks. | The dashed score-gap annotation and connected points add detail. The small labels take more effort to read on a phone. |
| Codex | Three CNN pose scores and their mean for each rank, using separate symbols. | The component scores show where models disagree. The four marks per row require more attention and are useful when inspecting the ranking. |

## Claude Opus 5.5 High

The version below uses the original marks, axes and numerical labels. The heading and notes were edited for clarity.

![Claude’s design. Pose score and predicted affinity are plotted in separate columns for every rank.](5v8o-hop-cpu-figure.svg)

## Gemini 4 Carbon High

![Carbon’s design. Lollipops show scores and a line connects predicted affinity values by pose rank.](5v8o-carbon.svg)

## Codex

![Codex’s design. Each of the three CNNs has a distinct symbol, with diamonds marking the mean.](5v8o-codex.svg)

The [Codex plot script](make-codex-figure.cjs) reads the [original results CSV](5v8o-hop-cpu-results.csv) with Node.js and writes the SVG.

```sh
node make-codex-figure.cjs 5v8o-hop-cpu-results.csv 5v8o-codex.svg
```
