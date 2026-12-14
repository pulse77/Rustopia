undefined4 * FUN_14006a64c(longlong param_1,undefined8 param_2)

{
  undefined4 *puVar1;
  undefined8 *puVar2;
  
  puVar1 = (undefined4 *)FUN_14006a6c8();
  if (puVar1 == (undefined4 *)0x0) {
    puVar1 = operator_new(0x48);
    if (puVar1 == (undefined4 *)0x0) {
      puVar1 = (undefined4 *)0x0;
    }
    else {
      *(undefined8 *)(puVar1 + 0xc) = 0;
      *(undefined8 *)(puVar1 + 0xe) = 0xf;
      *(undefined1 *)(puVar1 + 8) = 0;
      *puVar1 = 0;
      *(undefined8 *)(puVar1 + 0x10) = 0;
    }
    puVar2 = (undefined8 *)FUN_14006be60(param_1 + 8,param_2);
    *puVar2 = puVar1;
  }
  return puVar1;
}
