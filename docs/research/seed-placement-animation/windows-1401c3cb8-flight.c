ulonglong FUN_1401c3cb8(int *param_1)

{
  float *pfVar1;
  undefined4 uVar2;
  undefined8 uVar3;
  ulonglong uVar4;
  longlong lVar5;
  float fVar6;
  int iVar7;
  float extraout_XMM0_Da;
  float extraout_XMM0_Da_00;
  float fVar8;
  float local_res8;
  float local_resc;
  float local_res10;
  float local_res14;

  uVar3 = FUN_1400a2050();
  uVar2 = FUN_1400077e8(uVar3);
  uVar4 = FUN_140008a88(uVar2);
  if ((uint)param_1[0xf] < (uint)uVar4) {
    DAT_14040b420 = DAT_14040b420 + 0x52;
  }
  else {
    if (param_1[10] != 0) {
      if (param_1[10] != 2) {
        uVar3 = FUN_1401b4b64();
        lVar5 = FUN_1402564a0(uVar3,param_1[0xb]);
        if (lVar5 == 0) {
          DAT_14040b420 = DAT_14040b420 + 0x17;
          uVar4 = 0;
          goto LAB_1401c41b7;
        }
        fVar6 = *(float *)(lVar5 + 0x14);
        fVar8 = *(float *)(lVar5 + 0xc);
        param_1[1] = (int)(*(float *)(lVar5 + 0x10) * 0.5 + *(float *)(lVar5 + 8));
        param_1[2] = (int)(fVar6 * 0.5 + fVar8);
        DAT_14040b420 = DAT_14040b420 - ((int)DAT_14040b41c + (int)DAT_14040b424);
      }
      local_res8 = (float)param_1[1] - (float)param_1[3];
      local_resc = (float)param_1[2] - (float)param_1[4];
      FUN_14000f390(&local_res8);
      lVar5 = FUN_1400a2050();
      fVar6 = *(float *)(lVar5 + 0x30c) * 0.06 + (float)param_1[5];
      if (1.0 <= fVar6) {
        fVar6 = 1.0;
      }
      param_1[5] = (int)fVar6;
      DAT_14040b424 = DAT_14040b424 + 276169.0;
      lVar5 = FUN_1400a2050();
      pfVar1 = (float *)(param_1 + 6);
      fVar6 = *(float *)(lVar5 + 0x30c);
      *pfVar1 = local_res8 * (float)param_1[5] * fVar6 * 3.0 + *pfVar1;
      param_1[7] = (int)(local_resc * (float)param_1[5] * fVar6 * 3.0 + (float)param_1[7]);
      fVar6 = (float)FUN_14000ebec(pfVar1);
      if ((fVar6 != 0.0) && ((float)param_1[0xe] <= fVar6 && fVar6 != (float)param_1[0xe])) {
        FUN_14000f390(pfVar1);
        param_1[7] = (int)((float)param_1[0xe] * (float)param_1[7]);
        *pfVar1 = (float)param_1[0xe] * *pfVar1;
      }
      lVar5 = FUN_1400a2050();
      fVar6 = *(float *)(lVar5 + 0x30c);
      param_1[4] = (int)(fVar6 * (float)param_1[7] + (float)param_1[4]);
      param_1[3] = (int)(fVar6 * *pfVar1 + (float)param_1[3]);
      DAT_14040b424 = DAT_14040b424 + 7.0;
      FUN_1400a2050();
      pfVar1 = (float *)(param_1 + 9);
      fVar6 = (float)FUN_14008c4c4();
      *pfVar1 = fVar6;
      local_res10 = (float)param_1[3] - (float)param_1[1];
      local_res14 = (float)param_1[4] - (float)param_1[2];
      uVar4 = FUN_14000ebec(&local_res10);
      if (20.0 <= extraout_XMM0_Da_00) {
        return uVar4;
      }
      lVar5 = FUN_1400a2050();
      FUN_14008e514(pfVar1,0x3c23d70a,*(float *)(lVar5 + 0x30c) * 0.1);
      lVar5 = FUN_1400a2050();
      FUN_14008e514(param_1 + 0xd,0x3c23d70a,*(float *)(lVar5 + 0x30c) * 0.1);
      iVar7 = FUN_1402d3d58();
      uVar4 = (longlong)iVar7 * 0x51eb851f & 0xffffffff;
      if (iVar7 % 100 == 0x22) {
        uVar4 = (ulonglong)(uint)(int)DAT_14040b41c;
        DAT_14040b424 = DAT_14040b424 + (float)(int)DAT_14040b41c;
      }
      if ((0.02 < *pfVar1 || *pfVar1 == 0.02) &&
         (0.02 < (float)param_1[0xd] || (float)param_1[0xd] == 0.02)) {
        return uVar4;
      }
      goto LAB_1401c41b7;
    }
    local_res8 = (float)param_1[1] - (float)param_1[3];
    local_resc = (float)param_1[2] - (float)param_1[4];
    FUN_14000f390(&local_res8);
    lVar5 = FUN_1400a2050();
    param_1[5] = (int)(*(float *)(lVar5 + 0x30c) * 0.12 + (float)param_1[5]);
    DAT_14040b424 = DAT_14040b424 + 269191.0;
    fVar6 = (float)param_1[5];
    if (1.0 <= fVar6) {
      fVar6 = 1.0;
    }
    param_1[5] = (int)fVar6;
    lVar5 = FUN_1400a2050();
    fVar6 = *(float *)(lVar5 + 0x30c);
    lVar5 = FUN_1400a2050();
    pfVar1 = (float *)(param_1 + 6);
    fVar8 = *(float *)(lVar5 + 0x30c);
    *pfVar1 = local_res8 * (float)param_1[5] * fVar8 * fVar6 * 2.0 + *pfVar1;
    param_1[7] = (int)(local_resc * (float)param_1[5] * fVar8 * fVar6 * 2.0 + (float)param_1[7]);
    fVar6 = (float)FUN_14008fc8c();
    fVar8 = fVar6 * (float)param_1[0xe] * 0.0009765625;
    fVar6 = (float)FUN_14000ebec(pfVar1);
    if ((fVar6 != 0.0) && (fVar8 < fVar6)) {
      FUN_14000f390(pfVar1);
      param_1[7] = (int)(fVar8 * (float)param_1[7]);
      *pfVar1 = fVar8 * *pfVar1;
    }
    lVar5 = FUN_1400a2050();
    fVar6 = *(float *)(lVar5 + 0x30c);
    param_1[4] = (int)(fVar6 * (float)param_1[7] + (float)param_1[4]);
    param_1[3] = (int)(fVar6 * *pfVar1 + (float)param_1[3]);
    FUN_1400a2050();
    iVar7 = FUN_14008c4c4();
    param_1[9] = iVar7;
    local_res10 = (float)param_1[3] - (float)param_1[1];
    local_res14 = (float)param_1[4] - (float)param_1[2];
    fVar6 = (float)FUN_14000ebec(&local_res10);
    uVar4 = FUN_14008fc8c();
    fVar8 = fVar6 / (extraout_XMM0_Da / 7.0);
    if (fVar8 < (float)param_1[0xd]) {
      param_1[0xd] = (int)fVar8;
    }
    if (15.0 <= fVar6) {
      return uVar4;
    }
    DAT_14040b424 = DAT_14040b424 + -6160.89;
  }
  if (*param_1 == 0x70) {
    lVar5 = FUN_1401be0a8();
    uVar4 = 0;
    if (lVar5 != 0) {
      uVar4 = FUN_1401bd9e4(lVar5);
    }
  }
LAB_1401c41b7:
  *(undefined1 *)(param_1 + 0xc) = 1;
  return uVar4;
}
