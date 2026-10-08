
void FUN_14028503c(undefined4 param_1,undefined8 *param_2,longlong param_3)

{
  undefined8 *puVar1;
  longlong lVar2;

  if (param_3 != 0) {
    lVar2 = FUN_14007036c(0,param_2[2] + 5,1);
    **(undefined4 **)(lVar2 + 0x10) = param_1;
    puVar1 = param_2 + 2;
    if (0xf < (ulonglong)param_2[3]) {
      param_2 = (undefined8 *)*param_2;
    }
    FUN_1402c9a10(*(longlong *)(lVar2 + 0x10) + 4,param_2,*puVar1);
    FUN_1400705d8(param_3,0,lVar2);
  }
  return;
}
