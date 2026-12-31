# Investigating hangs

When a hang is detected, Gram will write a `.miniprof` trace file and log a message, something similar to

```log
2026-12-31T14:02:21+01:00 INFO  [gram::reliability] hang detected, trace file saved at: /Users/krig/Library/Logs/Gram/hang_traces/hang-DATE.miniprof
```

These traces can be converted to a file format that the [tracy](https://github.com/wolfpld/tracy) profiler can open.

> BTW, tracy seems to be AI slop, so at some point it would be of interest to move away from it.

Build the miniprofiler import from `tracy` according to the instructions, and convert the miniprof file:

- Clone the repo at `git@github.com:zed-industries/tracy.git` on the `v0.12.2` branch.

```sh
cd tracy
cd import
mkdir build
cd build
cmake -G Ninja -DCMAKE_BUILD_TYPE=Release ..
ninja
./tracy-import-miniprofiler /path/to/trace.miniprof /path/to/output.tracy
```

The converted trace can be opened in the web version at [tracy.nereid.pl](https://tracy.nereid.pl/).
