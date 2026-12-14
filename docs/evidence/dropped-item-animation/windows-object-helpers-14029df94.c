/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

float FUN_14029df94(longlong param_1)

{
  undefined4 uVar1;
  uint uVar2;
  int iVar3;
  uint uVar4;
  int iVar5;
  int iVar6;
  undefined8 uVar7;
  float fVar8;

  if (*(int *)(param_1 + 0x1c) == 0) {
    if (*(int *)(param_1 + 0x18) != 0) {
      uVar2 = *(uint *)(param_1 + 0x18);
      uVar7 = FUN_1400a2050();
      uVar1 = FUN_1400077e8(uVar7);
      uVar4 = FUN_140008a88(uVar1);
      if ((float)uVar4 <= (float)uVar2 + 630.0) {
        uVar7 = FUN_1400a2050();
        uVar1 = FUN_1400077e8(uVar7);
        iVar5 = FUN_140008a88(uVar1);
        iVar3 = *(int *)(param_1 + 0x18);
        uVar7 = FUN_1400a2050();
        uVar1 = FUN_1400077e8(uVar7);
        iVar6 = FUN_140008a88(uVar1);
        return ((float)(uint)(iVar6 - *(int *)(param_1 + 0x18)) / 630.0) *
               ((float)(uint)(iVar5 - iVar3) / 630.0);
      }
    }
    fVar8 = 1.0;
  }
  else {
    uVar7 = FUN_1400a2050();
    uVar1 = FUN_1400077e8(uVar7);
    uVar2 = FUN_140008a88(uVar1);
    if (*(int *)(param_1 + 0x1c) + 3000U < uVar2) {
      fVar8 = 1.0;
      DAT_14050be24 = DAT_14050be24 + 1.0;
      *(undefined4 *)(param_1 + 0x1c) = 0;
      *(byte *)(param_1 + 0x13) = *(byte *)(param_1 + 0x13) & 0xfe;
    }
    else if ((*(byte *)(param_1 + 0x13) & 1) == 0) {
      fVar8 = 0.995;
      _DAT_14050be20 = _DAT_14050be20 - ((int)DAT_14050be1c + (int)DAT_14050be24);
    }
    else {
      uVar7 = FUN_1400a2050();
      uVar1 = FUN_1400077e8(uVar7);
      iVar3 = FUN_140008a88(uVar1);
      fVar8 = (float)(uint)(iVar3 - *(int *)(param_1 + 0x1c)) / 1000.0;
      if (fVar8 <= 1.0) {
        fVar8 = 1.0 - fVar8;
      }
      else {
        fVar8 = 0.0;
      }
    }
  }
  return fVar8;
}
