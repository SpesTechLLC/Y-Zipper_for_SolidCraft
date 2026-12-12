# Y-Zipper for SolidCraft

**Y-Zipper Direct for SolidCraft** generates three straight rails and a detachable two-part slider without an input 3MF. It builds the wave teeth, ball-and-socket seats, guide grooves, and rotary lock as native SolidCraft solids, based on the paper and Grasshopper definition. [Paper and figures](https://hcie.csail.mit.edu/research/y-zipper/y-zipper.html) · [Grasshopper analysis](docs/upstream-analysis.md)

![Generating flat rails and the locking slider through the SolidCraft plugin menu and preview forms](examples/images/direct-workflow.gif)

## Generate directly in SolidCraft

1. Open a successful GitHub Actions run for `main`, download the `y-zipper-review` artifact, and extract `y-zipper-direct-0.5.0.zip`. Install the ZIP in SolidCraft 0.58.0 under **Preferences → Plugins → Install plugin…**. [GitHub Actions builds](https://github.com/SpesTechLLC/Y-Zipper_for_SolidCraft/actions/workflows/plugin.yml?query=branch%3Amain)
2. Open **Plugins → Generate straight rails**. The default makes three 63.58 mm rails with eight teeth each. Choose `flat` for printing or `closed` to see the assembled rod.
3. In a new design, run **Generate locking slider** to make the converger and separator in print orientation. **Running clearance** controls the gap at the guides and rotary lock. It defaults to 0.38 mm.
4. Use **Print chamfer** to adjust the bed-side edges of the teeth, the slider flange undersides, and the converger inlet. The default is 0.30 mm. Choose 0 to 0.50 mm in 0.01 mm increments. Enter 0 to omit the chamfer.
5. Save each design as `.sc` and export it as 3MF for printing.

The flexible bridge prints on the first layer in the flat layout. The converger has open lock tracks, and the separator's pins have tapered shoulders. The straight rails use an 8 mm pitch. Printed fit and interchangeability with the author's parts are unverified. [A1 slice comparison](docs/validation.md#v041-print-oriented-geometry-on-windows)

## Sweep along a centerline (v0.5.0 preview)

Build `dist/y-zipper-direct-0.5.0.zip` with `scripts/build.ps1`. The package adds **Generate Y-Zipper sweep** under **Plugins → Y-Zipper Direct for SolidCraft**.

1. Set **Centerline** to `bend` for a circular arc, `coil` for a helix, `line` for a straight axis, or `sketch`. For `sketch`, pick tangent lines and circular arcs in travel order from a single planar sketch.
2. Set **Cross-section twist** to turn the triangular section about the path tangent. A straight axis with a nonzero angle produces the screw motion.
3. Set **Layout** to `closed` for the assembled geometry or `flat` to develop the same stations into three print rails. **Validate Y-Zipper sweep** reports the station count and each flat rail length before generation.

Station spacing grows where the teeth need more clearance. The flat development uses distances between successive tooth seats on each rail. Regenerate after editing a sketch. Slider travel and the stiffness of printed curved designs still need physical testing. [Research project](https://hcie.csail.mit.edu/research/y-zipper/y-zipper.html) · [Roadmap](docs/roadmap.md)

## Build and export test pieces

Use Rust 1.94.1 with the `wasm32-unknown-unknown` target, wasm-tools 1.264.0, PowerShell 7, Node.js, and SolidCraft CLI 0.58.0. Run `pwsh -File scripts/build.ps1` to build the packages. Export the straight rails, slider and sweep samples with the following command.

```powershell
node scripts/verify-mcp.mjs dist/y-zipper-direct-0.5.0.zip --direct dist/sweep-preview
```

## Generate from the author's 3MF

Use **Y-Zipper Original for SolidCraft** with jiaji3DP's original 3MF to generate the geometry released on MakerWorld. [Source model](https://makerworld.com/models/2658782#profileId-2940552) · [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)

1. Open a successful GitHub Actions run for `main`, download the `y-zipper-review` artifact and extract `y-zipper-original-0.3.0.zip`. In SolidCraft 0.58.0, install it under **Preferences → Plugins → Install plugin…**. [GitHub Actions builds](https://github.com/SpesTechLLC/Y-Zipper_for_SolidCraft/actions/workflows/plugin.yml?query=branch%3Amain)
2. Download jiaji3DP's 3MF using the designer's print profile. Open **Plugins → Generate from Original Y-Zipper** and select the 3MF. [MakerWorld designer profile](https://makerworld.com/models/2658782#profileId-2940552)
3. Choose `strips` in **Parts**. Leave **Strip length (mm)** blank for the original 224.18 mm, or enter a length. SolidCraft reports the nearest length on the original 3.92 mm pitch. An input of 95 mm produces three 94.82 mm strips.
4. Run the same command with `slider` selected to generate the separator and converger together with their locks. Save each generated design as `.sc`, or export it as 3MF for printing. [MCP and print instructions (Japanese)](docs/original.ja.md)

## Build the importer

Use Rust 1.94.1 with the `wasm32-unknown-unknown` target, wasm-tools 1.264.0, PowerShell 7 and SolidCraft CLI 0.58.0. Run `pwsh -File scripts/build-original.ps1` to build the plugin ZIP. Pass `-Source3mf` with the author's file to also test generation and reopening in SolidCraft. [Build and verification guide (Japanese)](docs/original.ja.md#ビルドと出典)

## License

The SolidCraft implementation and documentation added by this fork are available under the MIT License to the extent the contributors hold rights in their work. The upstream Grasshopper definition and four PNGs retain their upstream MIT notice. The MakerWorld model and its adaptations follow the model's own terms. [MIT License](LICENSE) · [License and sources](docs/license-notes.md)

[日本語](README.ja.md)
