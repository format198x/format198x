# A disc Acorn's DFS wrote

`rom-disc.ssd` was written by the stock Acorn 1770 DFS ROM on a BBC Micro Model
B in MAME 0.289, starting from an empty 80-track side. It is cut short after the
last file. The contents are ours, not Acorn's: byte `i` of `HELLO` is `i * 7 MOD
251`, and of `SECOND` `i * 11 MOD 253`.

```text
*TITLE "ORACLE DISC"
*SAVE HELLO 1900 +123
*SAVE A.SECOND FFFF3000 FFFF4234 FFFF3003
*ACCESS HELLO L
*OPT 4,2
```
