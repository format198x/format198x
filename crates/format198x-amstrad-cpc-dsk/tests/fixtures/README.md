# A disk a CPC6128 wrote

`amsdos-rom.data` is the first 27 KB, in sector order, of a data-format disk
written by the stock ROMs in MAME 0.289's `cpc6128`. It holds the directory and
every file. The contents are ours, not Amstrad's:

- `10 PRINT "HELLO"` and `20 x=1.5:GOTO 10`, saved with `SAVE"TOKENS"` and then
  `SAVE"PLAIN",A`.
- `FOR I=0 TO 2499:POKE &4000+I,(I*7) MOD 251:NEXT`, saved with
  `SAVE"ORACLE",B,&4000,2500,&4003` and `SAVE"BIG",B,&4000,20000`.
