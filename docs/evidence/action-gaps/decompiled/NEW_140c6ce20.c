
float FUN_140c6ce20(longlong param_1)

{
  int iVar1;
  uint uVar2;
  undefined8 uVar3;
  undefined4 uStack_28;
  undefined4 uStack_24;
  undefined4 uStack_20;
  
  uVar3 = FUN_140c36220();
  uVar3 = FUN_140685510(uVar3,*(undefined2 *)(param_1 + 4));
  iVar1 = FUN_140c6f400(uVar3);
  if ((*(short *)(param_1 + 4) == 0xc80) || (*(short *)(param_1 + 4) == 0xc82)) {
    iVar1 = FUN_140c6c5c0(uVar3);
  }
  uStack_28 = (float)iVar1;
  if (uStack_28 == 0.0) {
    uStack_28 = 0.0001;
  }
  if (*(longlong *)(param_1 + 0x78) == 0) {
    uStack_20 = 0.0;
  }
  else {
    uVar2 = FUN_140c83e10(*(undefined8 *)(param_1 + 0x78));
    uStack_20 = (float)uVar2 / uStack_28;
  }
  uStack_24 = uStack_20;
  if ((*(short *)(param_1 + 4) == 0x29a0) && (*(longlong *)(param_1 + 0x78) != 0)) {
    iVar1 = FUN_140c6dda0(*(undefined8 *)(param_1 + 0x78));
    uStack_24 = (float)iVar1 / (uStack_28 / 60.0);
  }
  if (1.0 < uStack_24) {
    uStack_24 = 1.0;
  }
  return uStack_24;
}


