# bundle

Rust port of [packing-algorithms](https://github.com/ian-mendes02/packing-algorithms).

Although Python allowed for the rapid development of a functional prototype, the implementation proved to be excessively resource-intensive, leading to execution times exceeding 30 seconds for larger cart sizes. 

This implementation functions as a proof of concept, demonstrating that the proposed solutions can yield results efficiently when implemented in a more performant language, such as Rust, which allows for high optimization and significantly reduced overhead.

> [!NOTE]
> All CLI commands work the same as in the Python implementation, save for `generate-config`, which was removed.

To run the application, clone the repository and execute one of the available commands:

```bash
cargo run simulate <ffd|gga> --size <cart_size> [...options]
```

```bash
cargo run benchmark <rounds> [...options]
```

> [!NOTE]
> Configurable execution parameters were replaced by constants since they no longer required adjustments. The remaining configurable values can be found [here](./data/default_config.json).