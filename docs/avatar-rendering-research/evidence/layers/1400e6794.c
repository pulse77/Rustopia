
void FUN_1400e6794(longlong param_1,float param_2,float param_3,undefined4 param_4,
                  undefined4 param_5,char param_6,int param_7)

{
  uint uVar1;
  int iVar2;
  longlong lVar3;
  ulonglong uVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  int iVar7;
  uint uVar8;
  uint uVar9;
  undefined4 uVar10;
  int iVar11;
  float fVar12;
  float fVar13;
  undefined4 local_108;
  undefined4 local_104;
  float local_f8;
  float local_f4;
  float local_e8;
  float local_e4;
  float local_d8;
  float local_d4;
  float local_c8;
  float local_c4;
  float local_b8;
  float local_b4;
  
  iVar7 = DAT_14040a8ac + 0x18;
  iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 0x1358);
  uVar9 = (uint)*(byte *)(*(longlong *)(param_1 + 8) + 0x12d0);
  if ((iVar2 != 0) && (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) != '\t')) {
    if (iVar2 == 6) {
      DAT_14040a8ac = DAT_14040a8ac + 0x70;
      uVar1 = FUN_140008a88(0);
      iVar7 = DAT_14040a8ac;
      if (uVar1 % 300 < 100) {
        iVar2 = 7;
      }
    }
    DAT_14040a8ac = iVar7;
    iVar7 = DAT_14040a8ac;
    if ((*(char *)(*(longlong *)(param_1 + 8) + 0x12d0) - 3U & 0xfd) != 0) {
      uVar9 = iVar2 + 7;
    }
  }
  DAT_14040a8ac = iVar7;
  if ((*(char *)(*(longlong *)(param_1 + 8) + 0x1294) != '\t') && (iVar2 == 0)) {
    lVar3 = FUN_1400ad08c();
    if ((*(short *)(lVar3 + 8) == 0x492) &&
       (*(char *)(*(longlong *)(param_1 + 8) + 0x12d0) != '\x05')) {
      uVar9 = 0x17;
    }
    lVar3 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
    if ((*(short *)(lVar3 + 8) == 0x538) &&
       (*(char *)(*(longlong *)(param_1 + 8) + 0x12d0) != '\x05')) {
      uVar9 = 0x18;
    }
    lVar3 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
    if ((*(short *)(lVar3 + 8) == 0xa8a) &&
       (*(char *)(*(longlong *)(param_1 + 8) + 0x12d0) != '\x05')) {
      uVar9 = 7;
    }
  }
  if ((*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x14') ||
     (0.0 < *(float *)(*(longlong *)(param_1 + 8) + 0x1348))) {
    DAT_14040a8b0 = DAT_14040a8b0 + 1.0;
    fVar12 = (float)FUN_14008c478(0xbf800000,0x3f800000);
    param_2 = param_2 + fVar12;
    DAT_14040a8b0 = DAT_14040a8b0 + 170369.0;
    fVar12 = (float)FUN_14008c478(0xbf800000,0x3f800000);
    param_3 = param_3 + fVar12;
  }
  uVar1 = *(uint *)(*(longlong *)(param_1 + 8) + 0x1224);
  if ((uVar1 >> 0x11 & 1) != 0) {
    uVar9 = 0xb;
  }
  if ((uVar1 >> 0x10 & 1) != 0) {
    uVar9 = 5;
  }
  if (0.0 < *(float *)(*(longlong *)(param_1 + 8) + 0x1348)) {
    uVar9 = 0xb;
  }
  if (((((uVar1 >> 4 & 1) != 0) || (uVar4 = FUN_1400b8f08(), (uVar4 & 8) != 0)) ||
      ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 0xc & 1) != 0)) &&
     ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 2 & 1) == 0)) {
    return;
  }
  if (param_7 == 0) {
    uVar8 = (int)uVar9 >> 0x1f & 7;
    iVar7 = 0;
    uVar1 = uVar9 + uVar8;
    iVar2 = (uVar1 & 7) - uVar8;
    iVar11 = (int)uVar1 >> 3;
    do {
      lVar3 = *(longlong *)(param_1 + 8);
      uVar6 = *(undefined8 *)(param_1 + 0x68);
      uVar10 = *(undefined4 *)(lVar3 + 0x1218);
      if (iVar7 == 1) {
        uVar6 = *(undefined8 *)(param_1 + 0x78);
        uVar10 = param_5;
      }
      else if (iVar7 == 2) {
        DAT_14040a8b0 = DAT_14040a8b0 + 1.0;
        uVar6 = *(undefined8 *)(param_1 + 0x70);
        uVar10 = *(undefined4 *)(lVar3 + 0x121c);
      }
      local_f8 = *(float *)(param_1 + 0x48);
      local_f4 = *(float *)(param_1 + 0x4c);
      local_108 = 0;
      local_104 = 0;
      local_e8 = local_f8 * *(float *)(lVar3 + 0x12ac) + param_2;
      local_e4 = local_f4 * *(float *)(lVar3 + 0x12b0) + param_3;
      uVar5 = FUN_1401b4b80();
      FUN_1402a70d8(uVar5,uVar6,iVar2,iVar11,&local_e8,&local_f8,2,uVar10,0,&local_108,param_6,0);
      DAT_14040a8ac = DAT_14040a8ac + 0x4b;
      if (uVar9 == 0x1e) {
        if (DAT_14040a8b0 < 195.961) {
          DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
        }
        fVar13 = ((360.0 - *(float *)(*(longlong *)(param_1 + 8) + 0x129c) * 180.0) * 3.1415927) /
                 180.0;
        fVar12 = (float)FUN_1402cfcd0(fVar13);
        fVar12 = fVar12 + fVar12;
        fVar13 = (float)FUN_1402d0260(fVar13);
        if (param_6 != '\0') {
          fVar12 = -fVar12;
        }
        local_c8 = *(float *)(param_1 + 0x48);
        local_c4 = *(float *)(param_1 + 0x4c);
        local_d8 = 0.0;
        local_d4 = 0.0;
        local_b8 = fVar12 * local_c8 +
                   local_c8 * *(float *)(*(longlong *)(param_1 + 8) + 0x12ac) + param_2;
        local_b4 = (fVar13 + fVar13) * local_c4 +
                   local_c4 * *(float *)(*(longlong *)(param_1 + 8) + 0x12b0) + param_3;
        uVar5 = FUN_1401b4b80();
        FUN_1402a70d8(uVar5,uVar6,7,iVar11,&local_b8,&local_c8,2,uVar10,0,&local_d8,param_6,0);
      }
      iVar7 = iVar7 + 1;
    } while (iVar7 < 3);
    local_c8 = *(float *)(param_1 + 0x48);
    local_c4 = *(float *)(param_1 + 0x4c);
    local_b8 = 0.0;
    local_b4 = 0.0;
    local_d8 = local_c8 * *(float *)(*(longlong *)(param_1 + 8) + 0x12ac) + param_2;
    local_d4 = *(float *)(*(longlong *)(param_1 + 8) + 0x12b0) * *(float *)(param_1 + 0x4c) +
               param_3;
    uVar6 = FUN_1401b4b80();
    FUN_1402a70d8(uVar6,*(undefined8 *)(param_1 + 0x78),iVar2,iVar11 + 4,&local_d8,&local_c8,2,
                  param_4,0,&local_b8,param_6,0);
    if ((uVar9 == 0) && (lVar3 = *(longlong *)(param_1 + 8), 1.0 <= *(float *)(lVar3 + 0x1324))) {
      local_c8 = *(float *)(param_1 + 0x48);
      local_c4 = *(float *)(param_1 + 0x4c);
      local_b8 = 0.0;
      local_b4 = 0.0;
      local_d4 = local_c4 * *(float *)(lVar3 + 0x12b0) + param_3;
      local_d8 = *(float *)(lVar3 + 0x12ac) * *(float *)(param_1 + 0x48) + param_2;
      uVar6 = FUN_1401b4b80();
      FUN_1402a70d8(uVar6,*(undefined8 *)(param_1 + 0x78),5,3,&local_d8,&local_c8,2,param_4,0,
                    &local_b8,param_6,0);
    }
  }
  return;
}


