void FUN_14029ac30(longlong param_1,ulonglong param_2)

{
  longlong *plVar1;
  undefined2 uVar2;
  longlong *plVar3;
  ulonglong local_res10;
  
  local_res10 = param_2;
  FUN_14029b7cc();
  uVar2 = *(undefined2 *)(param_2 + 0xc);
  plVar1 = (longlong *)(param_1 + 0x1a0);
  plVar3 = *(longlong **)*plVar1;
  if (plVar3 != (longlong *)*plVar1) {
    do {
      if (*(longlong *)(plVar3[2] + 0x28) != 0) {
        if (DAT_14050be18 < 170.764) {
          DAT_14050be14 = DAT_14050be14 - DAT_14050be10;
        }
        FUN_1402975a0(*(undefined8 *)(plVar3[2] + 0x28),uVar2);
      }
      plVar3 = (longlong *)*plVar3;
    } while (plVar3 != (longlong *)*plVar1);
  }
  FUN_14029dd8c(plVar1,&local_res10);
  FUN_14029cf84(plVar1,local_res10 & 0xff);
  return;
}
