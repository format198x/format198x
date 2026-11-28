# AmigaDOS Hunk executables

This dependency-free crate reads a bounded AmigaDOS load-file dialect and
models the resulting memory at caller-supplied addresses. It exposes the
header, segment allocation and memory preference, CODE/DATA bytes, BSS size,
symbols and absolute 32-bit relocation groups.

`Executable::parse` accepts HUNK_HEADER, HUNK_CODE, HUNK_DATA, HUNK_BSS,
HUNK_RELOC32, HUNK_SYMBOL and HUNK_END. Names are byte strings with trailing
zero padding stripped. Relocation offsets are byte offsets and can be
two-byte aligned. The parser checks them against the source allocation and
restricts targets to hunks present in the file. It records resident names
for inspection. Resolving external resident-library allocations, overlay
trees, object input, and other record types is outside this dialect.

`Executable::materialize` takes bases in hunk-number order and a byte limit
for all allocations. It zero-fills the allocations, copies stored CODE and
DATA, and adds each target base to its source longword in file order with
32-bit wrapping arithmetic. The returned manifest records the old and new
values. The caller supplies the placement, including any chip/fast memory
requirements. This models payload bytes and relocation without simulating
AmigaDOS allocation, library lookup, or the runtime SegList links.

## Verification

- Commodore's [AmigaDOS Technical Reference Manual](https://retro-commodore.eu/files/downloads/amigamanuals-xiik.net/eBooks/AmigaDOS%20Technical%20Reference%20Manual%20-%20eBook-ENG.pdf),
  chapter 2, documents the header, payload records and relocation. Its worked
  executable on printed pp. 2-16–2-17 includes a byte offset of `$0e`.
- The [Amiga ROM Kernel Reference Manual: DOS](https://developer.amigaos3.net/sites/default/files/downloads/2024-10/Amiga_ROM_Kernel_Reference_Manual_DOS.pdf),
  §11.2.1, records the explicit memory-flags word introduced in AmigaDOS V33.
- `tests/three-hunks.asm` is an original three-section control. The optional
  differential test assembles it at test time with Asm198x and vasm. No
  generated executables or system software are needed in the checkout.

```sh
ASM198X_HUNK_REF=/path/to/asm198x VASM_HUNK_REF=/path/to/vasmm68k_mot \
  cargo test -p format198x-commodore-amiga-hunk --test load -- --ignored
```
