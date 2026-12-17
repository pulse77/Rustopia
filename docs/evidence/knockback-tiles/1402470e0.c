ulonglong FUN_1402470e0(longlong param_1)

{
  undefined4 uVar1;
  int iVar2;
  undefined8 uVar3;
  ulonglong uVar4;
  float fVar5;
  
  uVar3 = FUN_1400a2050();
  uVar1 = FUN_1400077e8(uVar3);
  uVar4 = FUN_140008a88(uVar1);
  if ((uint)uVar4 < *(uint *)(param_1 + 0x1b0)) {
    uVar4 = uVar4 & 0xffffffffffffff00;
  }
  else {
    fVar5 = DAT_14040b8f8 - DAT_14040b904 * 0.5;
    uVar3 = FUN_1400a2050();
    uVar1 = FUN_1400077e8(uVar3);
    iVar2 = FUN_140008a88(uVar1);
    iVar2 = iVar2 + (int)fVar5;
    *(int *)(param_1 + 0x1b0) = iVar2;
    uVar4 = CONCAT71((uint7)(uint3)((uint)iVar2 >> 8),1);
  }
  return uVar4;
}
