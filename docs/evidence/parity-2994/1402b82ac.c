
void FUN_1402b82ac(longlong param_1)

{
  ushort uVar1;
  ushort uVar2;
  longlong lVar3;
  undefined4 uVar4;
  int iVar5;
  undefined8 uVar6;
  ulonglong uVar7;
  uint uVar8;
  float fVar9;
  undefined4 local_res8;
  float local_resc;
  undefined1 local_40 [16];
  longlong local_30;
  longlong lStack_28;
  longlong local_20;
  
  DAT_14050be90 = DAT_14050be90 + 229765.0;
  local_30 = 0;
  lStack_28 = 0;
  local_20 = 0;
  if (DAT_14050be90 < 48.468) {
    DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
  }
  lVar3 = *(longlong *)(param_1 + 8);
  uVar6 = FUN_1401b4b80();
  uVar6 = FUN_1402a6fe0(uVar6,local_40);
  FUN_14029e35c(lVar3 + 0x48,uVar6,&local_30);
  local_res8 = 0;
  local_resc = 0.0;
  uVar8 = 0;
  if (lStack_28 - local_30 >> 3 != 0) {
    uVar7 = 0;
    do {
      lVar3 = local_30;
      uVar6 = FUN_1400a2050();
      uVar4 = FUN_1400077e8(uVar6);
      iVar5 = FUN_140008a88(uVar4);
      uVar1 = *(ushort *)(*(longlong *)(lVar3 + uVar7 * 8) + 0x10);
      uVar2 = *(ushort *)(*(longlong *)(lVar3 + uVar7 * 8) + 0x10);
      FUN_140091658((((uint)uVar2 + (uint)uVar2 * 4) * 2) % 600 + 1000,
                    iVar5 + ((uint)uVar1 + (uint)uVar1 * 4) * 2);
      fVar9 = (float)FUN_1400904ec();
      lVar3 = local_30;
      local_res8 = 0x40800000;
      local_resc = fVar9 * 3.0 + 12.0;
      uVar6 = *(undefined8 *)(local_30 + uVar7 * 8);
      uVar4 = FUN_14029df94(uVar6);
      lVar3 = *(longlong *)(lVar3 + uVar7 * 8);
      FUN_1402b8488(param_1,*(undefined2 *)(lVar3 + 0x10),lVar3 + 8,&local_res8,
                    *(undefined1 *)(lVar3 + 0x13),uVar4,0,0x80,uVar6,1,0,1);
      uVar8 = uVar8 + 1;
      uVar7 = (ulonglong)uVar8;
    } while (uVar7 < (ulonglong)(lStack_28 - local_30 >> 3));
  }
  if (local_30 != 0) {
    FUN_140004184(local_30,local_20 - local_30 >> 3,8);
  }
  return;
}

