# zigram

![ci](https://github.com/pkowwww/ZiGram/actions/workflows/ci.yml/badge.svg) ![release](https://github.com/pkowwww/ZiGram/actions/workflows/release.yml/badge.svg)

a fast, native, hackable telegram client written in zig. dear imgui + sdl3 gpu, tdlib for the protocol.
linux (wayland + x11), pre-alpha.

## build

requires zig 0.17.x, sdl3, freetype, fontconfig and d-bus dev libraries, a vulkan-capable gpu,
and your own api_id / api_hash from [my.telegram.org](https://my.telegram.org).

```bash
./scripts/fetch-tdlib.sh   # prebuilt libtdjson.so, checksum-pinned
./scripts/fetch-deps.sh    # sdl3 and dear imgui sources
./scripts/build-sdl.sh     # builds vendor/sdl/libSDL3.a
zig build                  # core, cli and gui
zig build run-gui          # launch the gui
zig build run-cli -- version
```

## configuration

create `~/.config/zigram/config.zon`:

```zig
.{
    .api_id = 12345,
    .api_hash = "your_api_hash_here",
}
```

never commit or share your api credentials.

## releases

every [release](https://github.com/pkowwww/ZiGram/releases) has a linux x86_64 tarball with
`zigram-gui`, `zigram-cli` and `libtdjson.so` — no building needed.

## license

apache-2.0. not affiliated with telegram.
