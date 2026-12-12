# Building Gram for Windows

## Dependencies

- Install [rustup](https://www.rust-lang.org/tools/install)
- Install [Visual Studio Build Tools for C++](https://visualstudio.microsoft.com/visual-cpp-build-tools/) or [Visual Studio](https://visualstudio.microsoft.com/downloads)
    - Desktop development with C++
    - C++ Spectre-mitigated libraries for x64/x86 (Latest MSVC)
    - Windows 11 SDK
- Install [CMake](https://cmake.org/download)
- Install [PowerShell v7.4+](https://learn.microsoft.com/en-us/powershell/scripting/install/install-powershell-on-windows)
- Install [WiX v3](https://github.com/wixtoolset/wix3/releases)

If you choose to install Visual Studio Build Tools for C++, be aware that this
installation is not automatically picked up by rustup. You must initialize your
environment variables by first launching "Developer PowerShell for VS" and then
compile.

### Notes

You should modify the `pg_hba.conf` file in the `data` directory to use `trust`
instead of `scram-sha-256` for the `host` method. Otherwise, the connection will
fail with the error `password authentication failed`. The `pg_hba.conf` file
typically locates at `C:\Program Files\PostgreSQL\17\data\pg_hba.conf`. After
the modification, the file should look like this:

```ini
# IPv4 local connections:
host    all             all             127.0.0.1/32            trust
# IPv6 local connections:
host    all             all             ::1/128                 trust
```

Also, if you are using a non-latin Windows version, you must modify
the`lc_messages` parameter in the `postgresql.conf` file in the `data` directory
to `English_United States.1252` (or whatever UTF8-compatible encoding you have).
Otherwise, the database will panic. The `postgresql.conf` file should look like
this:

```ini
# lc_messages = 'Chinese (Simplified)_China.936' # locale for system error message strings
lc_messages = 'English_United States.1252'
```

After this, you should restart the `postgresql` service. Press the `win` key +
`R` to launch the `Run` window. Type the `services.msc` and hit the `OK` button
to open the Services Manager. Then, find the `postgresql-x64-XX` service,
right-click on it, and select `Restart`.

## Using the build script

Run `.\scripts\build-windows.ps1` from the root of the repository.

| Parameter      | Default value                                        |
|----------------|------------------------------------------------------|
| ReleasePath    | `.\target\x86_64-pc-windows-msvc\release`            |
| WixContentPath | `.\target\x86_64-pc-windows-msvc\release\wix\x86_64` |
| WixToolsetPath | `$Env:WIX`                                           |

The build script builds both Gram and the Windows installers.

## Building from source

Once you have the dependencies installed, you can build Gram using
[Cargo](https://doc.rust-lang.org/cargo).

For a debug build:

```powershell
cargo run
```

For a release build:

```powershell
cargo run --release
```

And to run the tests:

```powershell
cargo test --workspace
```

## Installing from msys2

Gram does not support unofficial MSYS2 Gram packages built for Mingw-w64, and
instead uses [mingw-w64-zed](https://packages.msys2.org/base/mingw-w64-zed).

Please refer to
[MSYS2 documentation](https://www.msys2.org/docs/ides-editors/#zed) first.

## Troubleshooting

### Setting `RUSTFLAGS` env var breaks builds

If you set the `RUSTFLAGS` env var, it will override the `rustflags` settings in
`.cargo/config.toml` which is required to properly build Gram.

Since these settings can vary from time to time, the build errors you receive
may vary from linker errors, to other stranger errors.

If you'd like to add extra rust flags, you may do 1 of the following in
`.cargo/config.toml`:

Add your flags in the build section

```toml
[build]
rustflags = ["-C", "symbol-mangling-version=v0", "--cfg", "tokio_unstable"]
```

Add your flags in the windows target section

```toml
[target.'cfg(target_os = "windows")']
rustflags = [
  "--cfg",
  "windows_slim_errors",
  "-C",
  "target-feature=+crt-static",
]
```

Or, you can create a new `.cargo/config.toml` in the same folder as the Gram
repo (see below). This is particularly useful if you are doing CI builds since
you don't have to edit the original `.cargo/config.toml`.

```tree
upper_dir
├── .cargo          // <-- Make this folder
│   └── config.toml // <-- Make this file
└── gram
    ├── .cargo
    │   └── config.toml
    └── crates
        └── ...
```

In the new (above) `.cargo/config.toml`, if we wanted to add `--cfg gles` to our
rustflags, it would look like this

```toml
[target."cfg(all())"]
rustflags = ["--cfg", "gles"]
```

### Cargo errors claiming that a dependency is using unstable features

Try `cargo clean` and `cargo build`.

### `STATUS_ACCESS_VIOLATION`

This error can happen if you are using the "rust-lld.exe" linker. Consider
trying a different linker.

If you are using a global config, consider moving the Gram repository to a
nested directory and add a `.cargo/config.toml` with a custom linker config in
the parent directory.

See this issue for more information
[#12041](https://github.com/zed-industries/zed/issues/12041)

### Invalid RC path selected

Sometimes, depending on the security rules applied to your laptop, you may get
the following error while compiling Gram:

```powershell
error: failed to run custom build command for `gram(C:\Users\USER\src\gram\crates\gram)`

Caused by:
  process didn't exit successfully: `C:\Users\USER\src\gram\target\debug\build\gram-b24f1e9300107efc\build-script-build` (exit code: 1)
  --- stdout
  cargo:rerun-if-changed=../../.git/logs/HEAD
  cargo:rustc-env=GRAM_COMMIT_SHA=25e2e9c6727ba9b77415588cfa11fd969612adb7
  cargo:rustc-link-arg=/stack:8388608
  cargo:rerun-if-changed=resources/windows/app-icon.ico
  package.metadata.winresource does not exist
  Selected RC path: 'bin\x64\rc.exe'

  --- stderr
  The system cannot find the path specified. (os error 3)
warning: build failed, waiting for other jobs to finish...
```

In order to fix this issue, you can manually set the `GRAM_RC_TOOLKIT_PATH`
environment variable to the RC toolkit path. Usually, you can set it to:
`C:\Program Files (x86)\Windows Kits\10\bin\<SDK_version>\x64`.

See this [issue](https://github.com/zed-industries/zed/issues/18393) for more
information.

### Graphics issues

#### Gram fails to launch

Currently, Gram uses Vulkan as its graphics API on Windows. However, Vulkan
isn't always the most reliable on Windows, so if Gram fails to launch, it's
likely a Vulkan-related issue.

You can check the Gram log at: `C:\Users\YOU\AppData\Local\Gram\logs\Gram.log`

If you see messages like:

- `Gram failed to open a window: NoSupportedDeviceFound`
- `ERROR_INITIALIZATION_FAILED`
- `GPU Crashed`
- `ERROR_SURFACE_LOST_KHR`

Then Vulkan might not be working properly on your system. In most cases,
updating your GPU drivers may help resolve this.

If there's nothing Vulkan-related in the logs and you happen to have Bandicam
installed, try uninstalling it. Gram is currently not compatible with Bandicam.
