
void FUN_1401afd90(longlong param_1,int *param_2)

{
  float fVar1;
  int iVar2;
  float fVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  longlong lVar7;
  int *piVar8;
  uint uVar9;
  uint uVar10;
  undefined8 in_stack_ffffffffffffff68;
  undefined4 uVar11;
  float local_88;
  int local_84;
  float local_78;
  int local_74;

  uVar11 = (undefined4)((ulonglong)in_stack_ffffffffffffff68 >> 0x20);
  if (*param_2 == 0) {
    *param_2 = 5;
    param_2[4] = 0;
    if (*(longlong *)(param_2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  iVar5 = param_2[4];
  if (DAT_14040b380 < 29.8598) {
    DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
  }
  piVar8 = param_2 + 0x12;
  if (*piVar8 == 0) {
    *piVar8 = 9;
    param_2[0x16] = 0;
    if (*(longlong *)(param_2 + 0x22) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x22),piVar8);
    }
  }
  uVar9 = param_2[0x16];
  piVar8 = param_2 + 0x24;
  if (*piVar8 == 0) {
    *piVar8 = 9;
    param_2[0x28] = 0;
    if (*(longlong *)(param_2 + 0x34) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x34),piVar8);
    }
  }
  uVar10 = param_2[0x28];
  piVar8 = param_2 + 0x36;
  if (*piVar8 == 0) {
    *piVar8 = 3;
    param_2[0x3a] = 0;
    param_2[0x3b] = 0;
    if (*(longlong *)(param_2 + 0x46) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x46),piVar8);
    }
  }
  fVar1 = (float)param_2[0x3a];
  iVar2 = param_2[0x3b];
  piVar8 = param_2 + 0x48;
  if (*piVar8 == 0) {
    *piVar8 = 3;
    param_2[0x4c] = 0;
    param_2[0x4d] = 0;
    if (*(longlong *)(param_2 + 0x58) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x58),piVar8);
    }
  }
  fVar3 = (float)param_2[0x4c];
  piVar8 = param_2 + 0x5a;
  iVar4 = param_2[0x4d];
  if (*piVar8 == 0) {
    *piVar8 = 9;
    param_2[0x5e] = 0;
    if (*(longlong *)(param_2 + 0x6a) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x6a),piVar8);
    }
  }
  iVar6 = param_2[0x5e];
  local_78 = fVar3;
  local_74 = iVar4;
  if (iVar5 == 2) {
    DAT_14040b380 = DAT_14040b380 + 6.0;
    lVar7 = FUN_14029e880(*(longlong *)(param_1 + 0x128) + 0x48,uVar9);
    if (lVar7 == 0) {
      return;
    }
    FUN_14029e114(lVar7,fVar3,iVar4);
    uVar9 = (uint)*(ushort *)(lVar7 + 0x10);
    uVar10 = (uint)*(byte *)(lVar7 + 0x12);
  }
  else {
    if (iVar5 == 3) {
      lVar7 = FUN_1400a6e70();
      FUN_1401c4d04(lVar7 + 0x208,uVar9,uVar10,iVar6,CONCAT44(uVar11,(int)fVar3));
      return;
    }
    if (iVar5 == 4) {
      lVar7 = FUN_1400a6e70();
      FUN_1401c4c4c(lVar7 + 0x208,uVar9,uVar10,iVar6,&local_78);
      if (136.475 <= DAT_14040b380) {
        return;
      }
      DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
      return;
    }
    if (iVar5 == 5) {
      lVar7 = FUN_1400a6e70();
      FUN_1401c4f40(lVar7 + 0x208,uVar9,uVar10,&local_78,CONCAT44(uVar11,iVar6));
      return;
    }
    if (iVar5 == 6) {
      local_88 = fVar3;
      local_84 = iVar4;
      local_78 = fVar1;
      local_74 = iVar2;
      lVar7 = FUN_1400a6e70();
      FUN_1401c4960(lVar7 + 0x208,uVar9,uVar10,&local_78,&local_88);
      DAT_14040b380 = DAT_14040b380 + 7.0;
      return;
    }
  }
  if (iVar6 == -1) {
    local_88 = fVar1;
    local_84 = iVar2;
    lVar7 = FUN_1400a6e70();
    FUN_1401c4960(lVar7 + 0x208,uVar9,uVar10,&local_88,&local_78);
  }
  else {
    DAT_14040b380 = DAT_14040b380 + 9.0;
    lVar7 = FUN_1400a6e70();
    FUN_1401c4c4c(lVar7 + 0x208,uVar9,uVar10,iVar6,&local_78);
  }
  return;
}
