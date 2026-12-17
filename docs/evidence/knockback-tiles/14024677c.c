ulonglong FUN_14024677c(longlong param_1)

{
  undefined4 uVar1;
  int iVar2;
  undefined8 uVar3;
  ulonglong uVar4;
  
  uVar3 = FUN_1400a2050();
  uVar1 = FUN_1400077e8(uVar3);
  uVar4 = FUN_140008a88(uVar1);
  if (*(uint *)(param_1 + 0x228) < (uint)uVar4) {
    uVar3 = FUN_1400a2050();
    uVar1 = FUN_1400077e8(uVar3);
    iVar2 = FUN_140008a88(uVar1);
    *(int *)(param_1 + 0x228) = iVar2 + 0x96;
    uVar4 = CONCAT71((uint7)(uint3)((uint)(iVar2 + 0x96) >> 8),1);
  }
  else {
    uVar4 = uVar4 & 0xffffffffffffff00;
  }
  return uVar4;
}
