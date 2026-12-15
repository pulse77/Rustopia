
void FUN_1402ad0e4(longlong param_1)

{
  undefined4 uVar1;
  longlong lVar2;
  undefined8 uVar3;
  undefined1 local_res8 [8];
  undefined4 local_28;
  undefined4 local_24;
  
  if (*(longlong *)(param_1 + 0xb8) != 0) {
    if (DAT_14050be90 < 180.797) {
      DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
    }
    local_28 = *(undefined4 *)(param_1 + 0x98);
    local_24 = *(undefined4 *)(param_1 + 0x9c);
    (**(code **)(**(longlong **)(param_1 + 0xb8) + 0x28))(*(longlong **)(param_1 + 0xb8),&local_28);
    DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
    lVar2 = FUN_1400a6e18();
    uVar1 = *(undefined4 *)(lVar2 + 0x1320);
    lVar2 = **(longlong **)(param_1 + 0xb8);
    uVar3 = FUN_1402a6c20(param_1 + 0x78,local_res8);
    (**(code **)(lVar2 + 8))(*(undefined8 *)(param_1 + 0xb8),uVar3,uVar1);
  }
  return;
}

