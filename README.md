
# Beatcraft Editor

An app for editing Beatcraft's Mesh format, along with some other useful tools for Beat Saber.


## Feature roadmap

Beatcraft-specific features

- [x] Environment mesh editing
- [x] Environment layout editing
- [ ] Gameplay object model editing
- [ ] Custom saber editing
- [x] Accurate graphics preview toggle
- [ ] V2 lightshow previewing

General features
- [ ] Beatmap editor
- [ ] Lightshow editor
- [ ] Noodle tools
- [ ] Chroma tools
- [ ] Lighting event templates/macros
- [ ] Beatmap templates/macros


## Building from source

You can run `cargo x pack` to compile the app for your current OS, including packaging OpenAL.
```
Usage: cargo x pack [OPTIONS]

Options:
      --target <TARGET>       Target Triple [default: this machine]
      --include <FILE>        Extra file to put in the archive (repeatable)
      --features <FEATURES>   Build with only these features [default: all] [possible values: mapper, mesh-editor]
  -h, --help                  Print help
```

To build without packaging into an archive, just build the `beatcraft-editor`
package with cargo normally (`cargo build -p beatcraft-editor`)

by default, both the mesh editor and beatmap editor are included,
but you can select just one with feature flags (`mapper`, `mesh-editor`)

### Installing OpenAL

On Linux:
Install `openal-soft` with your distro's package manager.

On macOS:
Install with `brew install openal-soft`

On Windows:
Download the latest version from https://openal-soft.org/openal-binaries/ (or version 1.25.2 if you encounter errors later)
Extract it and copy these into the project's `lib` folder (create the folder if it doesn't exist):
    - `<unzipped-archive>/libs/Win64/OpenAL32.lib`
    - `<unzipped-archive>/bin/Win64/soft_oal.dll`
    - the entire `<unzipped-archive>/include` folder (so you have `lib/include/AL/al.h`)


# Licenses

The BeatcraftEditor project is licensed under the [LGPL-3.0 or later](LICENSE)

Release binaries include OpenAL source/binaries,
the licenses for it can be found [here](third-party-notices/licenses/OpenAL)
and are also included in the release binary and source archive.

