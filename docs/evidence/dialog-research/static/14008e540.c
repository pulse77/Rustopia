undefined8 *
FUN_14008e540(undefined8 *param_1,undefined8 *param_2,undefined1 param_3,undefined8 param_4)

{
  char cVar1;
  undefined8 *puVar2;
  uint uVar3;
  ulonglong uVar4;
  undefined4 uVar5;
  undefined8 uVar6;
  
  uVar6 = 0xfffffffffffffffe;
  param_1[2] = 0;
  param_1[3] = 0xf;
  param_1[2] = 0;
  puVar2 = param_1;
  if (0xf < (ulonglong)param_1[3]) {
    puVar2 = (undefined8 *)*param_1;
  }
  *(undefined1 *)puVar2 = 0;
  uVar5 = 1;
  uVar3 = 0;
  if (param_2[2] != 0) {
    uVar4 = 0;
    do {
      puVar2 = param_2;
      if (0xf < (ulonglong)param_2[3]) {
        puVar2 = (undefined8 *)*param_2;
      }
      cVar1 = FUN_14008e608(*(undefined1 *)(uVar4 + (longlong)puVar2),param_3);
      if (cVar1 != '\0') {
        puVar2 = param_2;
        if (0xf < (ulonglong)param_2[3]) {
          puVar2 = (undefined8 *)*param_2;
        }
        FUN_140014bfc(param_1,1,*(undefined1 *)(uVar4 + (longlong)puVar2),param_4,uVar5,uVar6);
      }
      uVar3 = uVar3 + 1;
      uVar4 = (ulonglong)uVar3;
    } while (uVar4 < (ulonglong)param_2[2]);
  }
  return param_1;
}
