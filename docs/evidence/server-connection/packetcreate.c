
undefined8 * FUN_14007036c(longlong param_1,longlong param_2,uint param_3)

{
  undefined8 *puVar1;
  longlong lVar2;

  puVar1 = (undefined8 *)FUN_14006e66c(0x30);
  if (puVar1 == (undefined8 *)0x0) {
LAB_14007039b:
    puVar1 = (undefined8 *)0x0;
  }
  else {
    if ((param_3 & 4) == 0) {
      if (param_2 == 0) {
        puVar1[2] = 0;
      }
      else {
        lVar2 = FUN_14006e66c(param_2);
        puVar1[2] = lVar2;
        if (lVar2 == 0) {
          _free_base(puVar1);
          goto LAB_14007039b;
        }
        if (param_1 != 0) {
          FUN_1402c9a10(lVar2,param_1,param_2);
        }
      }
    }
    else {
      puVar1[2] = param_1;
    }
    *puVar1 = 0;
    puVar1[4] = 0;
    puVar1[5] = 0;
    *(uint *)(puVar1 + 1) = param_3;
    puVar1[3] = param_2;
  }
  return puVar1;
}
