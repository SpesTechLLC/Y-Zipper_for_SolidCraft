# License and IP notes

## SolidCraft contributions and upstream files

The SolidCraft implementation and documentation added by this fork are available under the MIT License to the extent the contributors hold rights in their work. The root license includes both the fork contributors' notice and Cassius Xiang's original 2026 notice. The upstream Grasshopper definition `Y-zippers.gh` and images `1.png` through `4.png` come from the upstream repository. Include the applicable copyright notices and MIT permission text with copies or substantial portions. [Repository license](../LICENSE) · [Upstream license](https://github.com/Imran2205/y-zipper-design-tool/blob/main/LICENSE)

## MakerWorld model

The optional importer reads a 3MF supplied by the user. The repository and plugin packages contain no copy of the input 3MF. Jiaji3DP distributes the model under CC BY-NC-SA 4.0. The same conditions apply when sharing adaptations of the model, such as strips resized from the author's mesh. The demo `examples/images/original-workflow.gif` shows a length-adjusted model and the original slider. The model material depicted in the GIF comes from jiaji3DP and is covered by those terms. [Source model by jiaji3DP](https://makerworld.com/models/2658782#profileId-2940552) · [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)

## Dependencies

The SolidCraft WIT contract is vendored from v0.58.0 under SolidCraft’s offered MIT terms. Cargo.lock pins the Rust dependencies. `THIRD-PARTY-NOTICES.txt` lists their license expressions and provides MIT texts for the runtime dependency set. Build-time dependencies also include Zlib and Unicode-3.0 terms. Their build tooling is separate from the distributed component. [Third-party notices](../THIRD-PARTY-NOTICES.txt) · [SolidCraft license](https://github.com/tangency-labs/solidcraft/blob/v0.58.0/LICENSE-MIT)

## Mechanism references

William Freeman’s US4757577A describes multi-way fasteners. The CHI paper describes the earlier patent as expired. Google Patents also lists it as expired. Patent coverage for the newer research, the slider, related filings and other jurisdictions has not been established. The source-code license leaves those mechanism rights to separate review. [US4757577A](https://patents.google.com/patent/US4757577A/en) · [CHI paper](https://doi.org/10.1145/3772318.3790723)
