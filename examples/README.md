<img width="40%" height="40%" src="https://mech-lang.org/img/logo.png">

Mech is a language for developing **data-driven**, **reactive** systems like animations, games, and robots. It makes **composing**, **transforming**, and **distributing** data easy, allowing you to focus on the essential complexity of your project. 

Read about progress on our [blog](https://mech-lang.org/blog/), follow us on Twitter [@MechLang](https://twitter.com/MechLang), or join the mailing list: [talk@mech-lang.org](https://mech-lang.org/page/community/).

## Contents

- analog-clock - A maintained native/browser project using time, console, and scene hosts.
- browser-dom-demo - A static browser bundle demonstrating browser DOM grants.
- transactional-integrity - An integrity-constraint declaration example.
- aspirational - These programs don't yet work, but they will eventually once missing features are implemented.
- working - These programs are functional and demonstrate features that are implemented so far.

## Standalone CLI and hosted JIT

The standalone build includes the standard language, runtime, and CLI build tools.
It omits the file watcher used by `mech serve`.

```sh
RUSTFLAGS="-D warnings -A unused-imports" \
  cargo build --release --no-default-features \
    --features standard-standalone,cranelift_build --bin mech --example hosted_jit
```

## License

Apache 2.0
