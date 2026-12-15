
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14007bf80(longlong param_1,longlong param_2,float *param_3,float *param_4,uint param_5)

{
  int *piVar1;
  longlong lVar2;
  longlong lVar3;
  undefined8 uVar4;
  longlong *plVar5;
  longlong lVar6;
  char cVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  undefined4 local_res18;
  longlong local_78;
  undefined4 local_70;
  undefined4 local_6c;
  undefined1 local_60 [56];
  
  if (param_3[3] <= 0.0 && param_3[3] != 0.0) {
    return;
  }
  fVar8 = (float)FUN_140089f08();
  if (fVar8 < param_3[1]) {
    return;
  }
  cVar7 = (char)param_5;
  if (cVar7 == '\0') {
    return;
  }
  lVar3 = FUN_1400a2050();
  if (*(char *)(lVar3 + 0xad8) != '\0') {
    fVar8 = ceilf(param_3[3]);
    param_3[3] = fVar8;
    fVar8 = ceilf(param_3[2]);
    param_3[2] = fVar8;
    fVar8 = ceilf(param_3[1]);
    param_3[1] = fVar8;
    fVar8 = ceilf(*param_3);
    *param_3 = fVar8;
  }
  if (*(longlong *)(param_1 + 0x48) != 0) {
    uVar4 = FUN_14007d4ac(param_1 + 0x28,&local_78);
    plVar5 = (longlong *)FUN_14007cf40(uVar4,local_60,1);
    lVar3 = 0;
    if ((longlong *)*plVar5 != (longlong *)0x0) {
      lVar3 = *(longlong *)*plVar5;
    }
    if (**(longlong **)
          (*(longlong *)(lVar3 + 8) + (*(longlong *)(lVar3 + 0x10) - 1U & plVar5[2]) * 8) == param_2
       ) {
      uVar4 = FUN_14007d4ac(param_1 + 0x28,local_60);
      plVar5 = (longlong *)FUN_14007cf40(uVar4,&local_78,1);
      lVar3 = 0;
      if ((longlong *)*plVar5 != (longlong *)0x0) {
        lVar3 = *(longlong *)*plVar5;
      }
      piVar1 = (int *)(*(longlong *)
                        (*(longlong *)(lVar3 + 8) +
                        (*(longlong *)(lVar3 + 0x10) - 1U & plVar5[2]) * 8) + 8);
      *piVar1 = *piVar1 + 6;
      goto LAB_14007c0d4;
    }
  }
  local_6c = 0;
  local_70 = 6;
  local_78 = param_2;
  FUN_14007d4c8(param_1 + 0x28,&local_78);
LAB_14007c0d4:
  if (*(int *)(param_2 + 0x3c) == 2) {
    fVar8 = (float)(param_5 & 0xff) / 255.0;
    local_res18._0_2_ =
         CONCAT11((char)(longlong)((float)(param_5 >> 0x10 & 0xff) * fVar8),
                  (char)(longlong)((float)(param_5 >> 8 & 0xff) * fVar8));
    local_res18 = CONCAT13(cVar7,CONCAT12((char)(longlong)((float)(param_5 >> 0x18) * fVar8),
                                          (undefined2)local_res18));
  }
  else {
    local_res18._0_2_ = (undefined2)(param_5 >> 8);
    local_res18 = CONCAT22(CONCAT11(cVar7,(char)(param_5 >> 0x18)),(undefined2)local_res18);
  }
  if ((*(int *)(param_2 + 0x20) != 2000000000) || (*(longlong *)(param_2 + 0x60) != 0)) {
    *(longlong *)(param_1 + 8) = param_2;
    plVar5 = (longlong *)(param_1 + 0x10);
    FUN_14007d55c(plVar5,(*(longlong *)(param_1 + 0x18) - *plVar5) / 0x24 + 6);
    fVar8 = *param_3;
    lVar6 = (*(longlong *)(param_1 + 0x18) - *plVar5) / 0x24 + -6;
    lVar3 = *plVar5;
    *(float *)(lVar3 + lVar6 * 0x24) = fVar8;
    fVar9 = param_3[1];
    *(undefined4 *)(lVar3 + 8 + lVar6 * 0x24) = 0;
    *(float *)(lVar3 + 4 + lVar6 * 0x24) = fVar9;
    *(float *)(lVar3 + 0x24 + lVar6 * 0x24) = param_3[2];
    fVar9 = param_3[1];
    *(undefined4 *)(lVar3 + 0x2c + lVar6 * 0x24) = 0;
    *(float *)(lVar3 + 0x28 + lVar6 * 0x24) = fVar9;
    *(float *)(lVar3 + 0x48 + lVar6 * 0x24) = param_3[2];
    fVar9 = param_3[3];
    *(undefined4 *)(lVar3 + 0x50 + lVar6 * 0x24) = 0;
    *(float *)(lVar3 + 0x4c + lVar6 * 0x24) = fVar9;
    *(float *)(lVar3 + 0xb4 + lVar6 * 0x24) = *param_3;
    fVar9 = param_3[3];
    *(undefined4 *)(lVar3 + 0xbc + lVar6 * 0x24) = 0;
    *(float *)(lVar3 + 0xb8 + lVar6 * 0x24) = fVar9;
    *(undefined4 *)(lVar3 + 0x20 + lVar6 * 0x24) = local_res18;
    *(undefined4 *)(lVar3 + 0x44 + lVar6 * 0x24) = local_res18;
    *(undefined4 *)(lVar3 + 0x68 + lVar6 * 0x24) = local_res18;
    *(undefined4 *)(lVar3 + 0xd4 + lVar6 * 0x24) = local_res18;
    lVar2 = *(longlong *)(param_1 + 8);
    fVar11 = (float)*(int *)(lVar2 + 0x2c);
    fVar12 = (float)*(int *)(lVar2 + 0x30);
    fVar9 = fVar11 / (float)*(int *)(lVar2 + 0x24);
    fVar10 = fVar12 / (float)*(int *)(lVar2 + 0x28);
    _DAT_14040a020 = fVar9;
    _DAT_14040a024 = fVar10;
    *(float *)(lVar3 + 0xc + lVar6 * 0x24) = (*param_4 / fVar11) * fVar9;
    *(float *)(lVar3 + 0x10 + lVar6 * 0x24) =
         ((fVar12 - param_4[1]) / fVar12) * fVar10 + (1.0 - fVar10);
    *(float *)(lVar3 + 0x30 + lVar6 * 0x24) = (param_4[2] / fVar11) * fVar9;
    *(float *)(lVar3 + 0x34 + lVar6 * 0x24) =
         ((fVar12 - param_4[1]) / fVar12) * fVar10 + (1.0 - fVar10);
    *(float *)(lVar3 + 0x54 + lVar6 * 0x24) = (param_4[2] / fVar11) * fVar9;
    *(float *)(lVar3 + 0x58 + lVar6 * 0x24) = 1.0 - (param_4[3] / fVar12) * fVar10;
    *(float *)(lVar3 + 0xc0 + lVar6 * 0x24) = (*param_4 / fVar11) * fVar9;
    *(float *)(lVar3 + 0xc4 + lVar6 * 0x24) = 1.0 - (param_4[3] / fVar12) * fVar10;
    *(float *)(lVar3 + 0x6c + lVar6 * 0x24) = fVar8;
    *(undefined4 *)(lVar3 + 0x70 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 4 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x74 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 8 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x78 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0xc + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x7c + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x10 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x80 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x14 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x84 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x18 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x88 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x1c + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x8c + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x20 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x90 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x48 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x94 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x4c + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x98 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x50 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0x9c + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x54 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0xa0 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x58 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0xa4 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x5c + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0xa8 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x60 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0xac + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 100 + lVar6 * 0x24);
    *(undefined4 *)(lVar3 + 0xb0 + lVar6 * 0x24) = *(undefined4 *)(lVar3 + 0x68 + lVar6 * 0x24);
  }
  return;
}

