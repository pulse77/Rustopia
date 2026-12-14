
undefined8 * FUN_1412a0820(longlong param_1,longlong param_2,uint param_3)

{
  undefined8 *puVar1;
  longlong lVar2;

  puVar1 = (undefined8 *)func_0x00014129e980(0x30);
  if (puVar1 != (undefined8 *)0x0) {
    if ((param_3 & 4) == 0) {
      if (param_2 == 0) {
        puVar1[2] = 0;
      }
      else {
        lVar2 = func_0x00014129e980(param_2);
        puVar1[2] = lVar2;
        if (lVar2 == 0) {
          func_0x00014129e910(puVar1);
          return (undefined8 *)0x0;
        }
        if (param_1 != 0) {
          func_0x00014196d7f0(lVar2,param_1,param_2);
        }
      }
    }
    else {
      puVar1[2] = param_1;
    }
    *puVar1 = 0;
    *(uint *)(puVar1 + 1) = param_3;
    puVar1[3] = param_2;
    puVar1[4] = 0;
    puVar1[5] = 0;
  }
  return puVar1;
}
