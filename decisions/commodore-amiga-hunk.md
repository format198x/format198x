# Amiga Hunk executables belong in Format198x

[Asm198x already writes the executable format](https://github.com/asm198x/asm198x/blob/7b164f96a43880efdda1cf29c0f3ed89917a1007/crates/asm198x/src/dialects/vasm/hunk.rs).
[Emu198x DOSLab](https://github.com/emu198x/emu198x/issues/824) needs an
independent reader to check the bytes produced by guest `LoadSeg`.
The crate gives both projects a common file-format boundary and can
be used on the host without assembler or emulator dependencies.

The reader keeps the declared allocation and stored content size separately.
The caller supplies segment addresses and caps the total allocated bytes.
That lets a test use observed guest addresses and compare the loaded image
and relocation records while leaving allocation and SegList construction
to AmigaDOS. The [crate README](../crates/format198x-commodore-amiga-hunk/README.md)
records the supported dialect, manual references, and cross-assembler check.
