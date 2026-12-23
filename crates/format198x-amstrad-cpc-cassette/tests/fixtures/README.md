# Records a CPC464 ROM saved

Each file is one record, from its sync byte to the end of its trailer. MAME
0.289's `cpc464` ran the stock ROM, and the pulses it recorded were read back
as bits. The contents are ours, not Amstrad's.

- `rom-binary-*`: `FOR I=0 TO 2499:POKE &4000+I,(I*7) MOD 251:NEXT`, then
  `SAVE"ORACLE",B,&4000,2500,&4003`. Two blocks.
- `rom-basic-*`: `10 PRINT "HELLO"`, then `SAVE"HELLO"`. One block.
