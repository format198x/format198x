        section instructions,code
        move.l  #table+4,d0
        move.l  #reserve,d1
        rts

        section values,data_c
table:  dc.l    $aabbccdd,$11223344
        dc.l    reserve

        section storage,bss
reserve: ds.l   3
