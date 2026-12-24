# Changelog

## [0.1.0]

- List LHA and LZH archives with level 0, 1 and 2 headers: path, sizes, date,
  packing method, comment and CRC.
- Unpack files stored or packed with `-lh1-`, `-lh4-`, `-lh5-`, `-lh6-` and
  `-lh7-`, with a size limit and the CRC checked.
- `safe_path` refuses paths that would leave the folder being unpacked into.
