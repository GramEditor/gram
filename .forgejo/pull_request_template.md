<!-- Please put pull request description above -->

## Checklist

The [CONTRIBUTING.md](https://codeberg.org/GramEditor/gram/src/branch/main/CONTRIBUTING.md) contains helpful information for first-time contributors.

### Compliance

- [ ] I have read and agree to the [Gram Code of Conduct](https://codeberg.org/GramEditor/gram/src/branch/main/CODE_OF_CONDUCT.md).
- [ ] I have signed my commits using a [GPG or SSH key](https://codeberg.org/GramEditor/gram/src/branch/main/CONTRIBUTING.md).

### Rust changes

<!--
You can skip and remove this section if your changes do not involve Rust code.

See also 'script/dev.sh'
-->

- [ ] `cargo check --workspace --all-targets --locked` passes.
- [ ] `cargo fmt --all -- --check` passes.
- [ ] `./script/clippy.sh` passes.

#### Rust tests

<!--
You can skip and remove this section if your changes do not involve Rust code
and tests. All the tests should either pass or be skipped.
-->

- [ ] `./script/dev.sh test` (optional).

### Documentation

- [ ] I have updated the [documentation](https://codeberg.org/GramEditor/gram/src/branch/main/docs) to reflect this change.
- [ ] This change does not require documentation updates.

### Release notes

- [ ] This change is user-facing (feature, bug fix, performance, etc.). A release note should be added.
- [ ] This change is internal (refactor, dependency upgrade, CI, etc.). No release note is needed.
