
```
$ LD_BIND_NOW=1 LD_PRELOAD=./target/debug/libqbdi_preload_test.so /bin/ls
qbdipreload_on_start - Main addr is 0x55b687270760
qbdipreload_on_premain - gpr_ctx : 0x7ffdf34518c0, fpu_ctx: 0x7ffdf34518c0
qbdipreload_on_main - argc : 1, argv: 0x7ffdf3451f58
qbdipreload_on_run - start=94242439890784, stop=140494948338954
qbdipreload_on_exit
```