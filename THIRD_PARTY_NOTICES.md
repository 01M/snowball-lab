# Third-party notices and licensing scope

The original Snowball Lab source and documentation, to the extent the project contributors have the rights to license them, are offered under the [MIT License](LICENSE). This does not relicense third-party code, dependencies, trademarks or assets. Any third-party material remains subject to its own terms.

## Sunbird SDK

Snowball Lab's Rust/WASM plugin uses the Sunbird SDK and its macros and generated interfaces from [sunbird-tools/sunbird](https://github.com/sunbird-tools/sunbird). The build script for the released v2.1.0 pins upstream revision [3c0869fec4353e1dd46355c78f9b515c9eb0ffda](https://github.com/sunbird-tools/sunbird/tree/3c0869fec4353e1dd46355c78f9b515c9eb0ffda). The upstream workspace declares EUPL-1.2.

- [Upstream source and copyright/license notices](https://github.com/sunbird-tools/sunbird/tree/3c0869fec4353e1dd46355c78f9b515c9eb0ffda)
- [Upstream license at the pinned revision](https://github.com/sunbird-tools/sunbird/blob/3c0869fec4353e1dd46355c78f9b515c9eb0ffda/LICENSE)
- [Verbatim copy of the upstream EUPL-1.2 license](licenses/EUPL-1.2.txt)
- [Snowball Lab v2.1.0 source](https://github.com/01M/snowball-lab/tree/v2.1.0) and [build instructions](wasm/README.md)

SDK components incorporated into the compiled WASM retain their applicable upstream terms. Do not interpret the MIT notice for original Snowball Lab source as an MIT-only license for the combined binary. The EUPL's interoperability and derivative-work provisions, as applicable, must be respected.

The SDK also has transitive dependencies (including talc and wit-bindgen); their respective license and attribution requirements remain applicable. This notice is not an exhaustive dependency attribution inventory or legal determination of the combined binary's licensing. Before distributing future builds, review the resolved dependency graph and required notices, and include applicable license texts and source-access information with the distribution.

The project is independent of Discord and Sunbird. Their names identify the supported environment and do not imply endorsement.
