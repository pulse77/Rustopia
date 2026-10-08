
void FUN_140093cbc(undefined8 *param_1,longlong param_2,int *param_3,char param_4)

{
  ushort uVar1;
  undefined8 *puVar2;
  ulonglong uVar3;

  if (param_4 == '\0') {
    uVar1 = *(ushort *)(*param_3 + param_2);
    uVar3 = (ulonglong)uVar1;
    *param_3 = *param_3 + 2;
    if ((ulonglong)param_1[2] < uVar3) {
      FUN_140014bfc(param_1,uVar3 - param_1[2],0);
    }
    else {
      param_1[2] = uVar3;
      puVar2 = param_1;
      if (0xf < (ulonglong)param_1[3]) {
        puVar2 = (undefined8 *)*param_1;
      }
      *(undefined1 *)((longlong)puVar2 + uVar3) = 0;
    }
    if (0xf < (ulonglong)param_1[3]) {
      param_1 = (undefined8 *)*param_1;
    }
    puVar2 = (undefined8 *)(*param_3 + param_2);
  }
  else {
    uVar1 = *(ushort *)(param_1 + 2);
    *(ushort *)(*param_3 + param_2) = uVar1;
    *param_3 = *param_3 + 2;
    puVar2 = param_1;
    if (0xf < (ulonglong)param_1[3]) {
      puVar2 = (undefined8 *)*param_1;
    }
    param_1 = (undefined8 *)(*param_3 + param_2);
    uVar3 = (ulonglong)uVar1;
  }
  FUN_1402c9a10(param_1,puVar2,uVar3);
  *param_3 = *param_3 + (uint)uVar1;
  return;
}
