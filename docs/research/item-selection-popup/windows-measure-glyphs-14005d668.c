void FUN_14005d668(longlong param_1,undefined8 *param_2,short *param_3,int param_4,float param_5)

{
  short *psVar1;
  char cVar2;
  short sVar3;
  int iVar4;
  ulonglong uVar5;
  int iVar6;
  ulonglong uVar7;
  ulonglong uVar8;
  ulonglong uVar9;
  short *psVar10;
  short *psVar11;
  ulonglong uVar12;
  ulonglong uVar13;
  float fVar14;
  float fVar15;
  int local_res8;
  undefined8 uStack_b0;
  longlong *local_a8;
  undefined8 uStack_a0;
  undefined8 local_98;
  undefined8 local_90;
  undefined8 local_88;

  fVar15 = 0.0;
  uStack_b0 = 0;
  local_a8 = (longlong *)0x0;
  uStack_a0 = 0;
  uVar7 = 0;
  local_98 = 0;
  local_90 = 0;
  local_88 = 0;
  local_a8 = (longlong *)FUN_140004b9c(1,0x10,1);
  if (local_a8 != (longlong *)0x0) {
    *local_a8 = 0;
    local_a8[1] = 0;
  }
  *local_a8 = (longlong)&local_a8;
  if ((*(int *)(param_1 + 0xe0) == 2000000000) && (*(longlong *)(param_1 + 0x120) == 0)) {
    *param_2 = 0;
    param_2[1] = 0;
    FUN_1400999a8("Error: Font not loaded!");
    goto LAB_14005d8d1;
  }
  local_res8 = 0;
  if (param_4 < 1) {
LAB_14005d8c0:
    uStack_b0 = CONCAT44(uStack_b0._4_4_,fVar15);
  }
  else {
    psVar11 = param_3 + -1;
    uStack_b0._4_4_ = 0.0;
    uStack_b0._0_4_ = 0.0;
    uVar8 = uVar7;
    uVar12 = uVar7;
    uVar13 = uVar7;
    psVar1 = param_3;
    do {
      psVar10 = psVar1 + 1;
      iVar6 = (int)uVar7;
      cVar2 = FUN_14005f170(param_1,param_3 + iVar6,&local_a8);
      uVar5 = 0;
      uVar9 = uVar8;
      if (cVar2 == '\0') {
        if (param_3[uVar13] == 10) {
          local_res8 = local_res8 + 1;
          if ((float)uStack_b0 <= fVar15) {
            uStack_b0._0_4_ = fVar15;
          }
          fVar15 = 0.0;
        }
        else if ((*(char *)(param_1 + 0xb8) == '\0') && (param_3[uVar13] == 0x20)) {
          fVar15 = fVar15 + (float)(int)*(short *)(param_1 + 0x1e) * param_5;
        }
        else {
          iVar4 = (uint)(ushort)param_3[uVar13] - (int)*(short *)(param_1 + 0x1a);
          if (-1 < iVar4) {
            if (uVar12 != 0) {
              fVar14 = (float)FUN_14005f25c(param_1,*psVar11);
              fVar15 = fVar15 + fVar14 * param_5;
            }
            uVar9 = (longlong)iVar4 * 0x20 + *(longlong *)(param_1 + 0xa0);
            sVar3 = *(short *)(uVar9 + 0x1c);
            if (sVar3 == 0) {
              sVar3 = *(short *)(uVar9 + 4);
            }
            fVar15 = (float)(int)sVar3 * param_5 + fVar15;
            fVar14 = (float)(int)*(short *)(param_1 + 0x12) * param_5 * (float)local_res8 + 0.0 +
                     (float)(int)*(short *)(uVar9 + 6) * param_5 +
                     ((float)(int)*(short *)(uVar9 + 10) + *(float *)(param_1 + 0x158)) * param_5;
            uVar5 = uVar8;
            if (uStack_b0._4_4_ <= fVar14) {
              uStack_b0._4_4_ = fVar14;
            }
          }
        }
      }
      else {
        uVar5 = uVar12;
        if (*psVar10 != 0) {
          iVar6 = iVar6 + 1;
          uVar13 = uVar13 + 1;
          psVar10 = psVar1 + 2;
          psVar11 = psVar11 + 1;
        }
      }
      uVar7 = (ulonglong)(iVar6 + 1U);
      uVar13 = uVar13 + 1;
      psVar11 = psVar11 + 1;
      uVar8 = uVar9;
      uVar12 = uVar5;
      psVar1 = psVar10;
    } while ((int)(iVar6 + 1U) < param_4);
    if ((float)uStack_b0 <= fVar15) goto LAB_14005d8c0;
  }
  *param_2 = 0;
  param_2[1] = uStack_b0;
LAB_14005d8d1:
  FUN_14003cf50(&local_a8);
  FUN_140004184(local_a8,1,0x10);
  return;
}
