ulonglong FUN_140af3b90(longlong param_1)

{
  undefined4 uVar1;
  int iVar2;
  undefined8 uVar3;
  ulonglong uVar4;
  
  uVar3 = FUN_140991290();
  uVar1 = FUN_140df73c0(uVar3);
  uVar4 = FUN_140df76e0(uVar1);
  if (*(uint *)(param_1 + 0x188) < (uint)uVar4) {
    uVar3 = FUN_140991290();
    uVar1 = FUN_140df73c0(uVar3);
    iVar2 = FUN_140df76e0(uVar1);
    *(int *)(param_1 + 0x188) = iVar2 + 0x96;
    return CONCAT71((uint7)(uint3)((uint)(iVar2 + 0x96) >> 8),1);
  }
  return uVar4 & 0xffffffffffffff00;
}
