void FUN_1400ebc04(longlong param_1,float param_2,float param_3,int param_4,uint param_5,
                  char param_6)

{
  byte bVar1;
  undefined1 uVar2;
  longlong *plVar3;
  bool bVar4;
  undefined4 uVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong lVar8;
  undefined8 uVar9;
  longlong *plVar10;
  ulonglong uVar11;
  uint uVar12;
  int iVar13;
  ulonglong uVar14;
  float fVar15;
  uint local_res8;
  longlong local_b0;
  float local_a8;
  float local_a4;
  float local_98;
  float local_94;
  float local_88;
  float local_84;

  lVar7 = *(longlong *)(param_1 + 8);
  uVar14 = 0;
  if ((*(char *)(lVar7 + 0x125e) == '\0') && (param_4 != 0)) {
    plVar10 = *(longlong **)(lVar7 + 0x1600);
    bVar4 = false;
    uVar11 = (ulonglong)((longlong)*(longlong **)(lVar7 + 0x1608) + (7 - (longlong)plVar10)) >> 3;
    if (*(longlong **)(lVar7 + 0x1608) < plVar10) {
      uVar11 = uVar14;
    }
    if (uVar11 != 0) {
      do {
        plVar3 = (longlong *)*plVar10;
        if (*(int *)((longlong)plVar3 + 0x1c) == param_4) {
          if (((param_4 - 0x1f86U & 0xfffffff9) == 0) && (param_4 != 0x1f8c)) {
            param_3 = param_3 - *(float *)(param_1 + 0x4c) * 16.0;
          }
          (**(code **)(*plVar3 + 0xc0))(plVar3,param_2);
          bVar4 = true;
        }
        plVar10 = plVar10 + 1;
        uVar14 = uVar14 + 1;
      } while (uVar14 != uVar11);
      if (bVar4) {
        return;
      }
    }
    uVar6 = FUN_1400a6ea0();
    uVar6 = FUN_1402a5bcc(uVar6,(longlong)param_4 & 0xffff,0);
    lVar7 = FUN_1400a20d8();
    uVar12 = 0;
    DAT_14040a8b0 = DAT_14040a8b0 + 126073.0;
    local_b0 = 0;
    local_res8 = param_5;
    lVar7 = (longlong)param_4 * 0x378 + *(longlong *)(lVar7 + 8);
    if ((*(int *)(lVar7 + 0x58) == 4) || (*(int *)(lVar7 + 0x58) == 7)) {
      lVar8 = FUN_1400a2050();
      uVar12 = *(uint *)(lVar8 + 0x2ec) / 200 & 1;
    }
    if (((param_4 == 0x1bd6) || (param_4 == 0x1c58)) && (param_6 == '\0')) {
      uVar12 = 1;
    }
    if (((*(char *)(*(longlong *)(param_1 + 8) + 0x12d0) == '\0') &&
        (1.0 <= *(float *)(*(longlong *)(param_1 + 8) + 0x1324))) && (param_4 == 0x972)) {
      uVar12 = uVar12 + 1;
    }
    if (((*(uint *)(lVar7 + 0x58) < 0x28) &&
        ((0xc008500000U >> ((longlong)*(int *)(lVar7 + 0x58) & 0x3fU) & 1) != 0)) &&
       (0xe0 < (param_5 & 0xff))) {
      uVar9 = FUN_1400a20d8();
      local_b0 = FUN_140278860(uVar9,param_4 + 1);
      local_res8 = FUN_1400905d4(*(undefined4 *)(local_b0 + 0xc4),param_5);
    }
    if ((1 < *(int *)(param_1 + 0x3c)) && (0xe0 < (param_5 & 0xff))) {
      param_5 = 0xff00ff;
      local_res8 = 0xff00ff;
    }
    if ((*(int *)(lVar7 + 0x58) == 0x19) && (0xe0 < (param_5 & 0xff))) {
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      uVar5 = FUN_1400d9bdc((int)(float)*(int *)(lVar7 + 0x10c));
      local_res8 = FUN_1400905d4(uVar5,local_res8);
    }
    lVar8 = *(longlong *)(param_1 + 8);
    if ((*(int *)(lVar8 + 0x15e4) != 0) && (0xe0 < (local_res8 & 0xff))) {
      local_res8 = *(uint *)(lVar8 + 0x15ec);
    }
    local_94 = *(float *)(param_1 + 0x4c);
    local_98 = *(float *)(param_1 + 0x48);
    local_a8 = 0.0;
    local_a4 = 0.0;
    bVar1 = *(byte *)(lVar7 + 0x60);
    uVar2 = *(undefined1 *)(lVar7 + 0x61);
    local_88 = *(float *)(lVar8 + 0x12ac) * 0.5 * local_98 + param_2;
    local_84 = *(float *)(lVar8 + 0x12b0) * 0.5 * local_94 + (param_3 - local_94 * 16.0);
    uVar9 = FUN_1401b4b80();
    FUN_1402a70d8(uVar9,uVar6,bVar1 + uVar12,uVar2,&local_88,&local_98,2,local_res8,0,&local_a8,
                  param_6,0);
    DAT_14040a8b0 = DAT_14040a8b0 + 110112.0;
    if (((*(uint *)(lVar7 + 0x58) < 0x28) &&
        ((0xc008500000U >> ((longlong)*(int *)(lVar7 + 0x58) & 0x3fU) & 1) != 0)) &&
       (0xe0 < (byte)param_5)) {
      local_res8 = FUN_1400905d4(*(undefined4 *)(local_b0 + 200),param_5);
      local_94 = *(float *)(param_1 + 0x4c);
      uVar12 = uVar12 + 1;
      local_98 = *(float *)(param_1 + 0x48);
      local_88 = 0.0;
      local_84 = 0.0;
      bVar1 = *(byte *)(lVar7 + 0x60);
      uVar2 = *(undefined1 *)(lVar7 + 0x61);
      local_a8 = *(float *)(*(longlong *)(param_1 + 8) + 0x12ac) * 0.5 * local_98 + param_2;
      local_a4 = (param_3 - local_94 * 16.0) +
                 *(float *)(*(longlong *)(param_1 + 8) + 0x12b0) * 0.5 * local_94;
      uVar9 = FUN_1401b4b80();
      FUN_1402a70d8(uVar9,uVar6,bVar1 + uVar12,uVar2,&local_a8,&local_98,2,local_res8,0,&local_88,
                    param_6,0);
    }
    if ((param_4 == 0x620) || (param_4 == 0xa22)) {
      if (DAT_14040a8b0 < 176.394) {
        DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
      }
      DAT_14040a8b0 = DAT_14040a8b0 + 93747.4;
      DAT_14040a8ac = DAT_14040a8ac + 1;
      iVar13 = 0;
      do {
        local_a8 = (((float)iVar13 * 25.0) / 5.0 - 12.0) * *(float *)(param_1 + 0x48);
        if (param_6 == '\0') {
          local_a8 = local_a8 + param_2;
        }
        else {
          local_a8 = (param_2 + 1.0) - local_a8;
        }
        local_94 = *(float *)(param_1 + 0x4c);
        local_98 = *(float *)(param_1 + 0x48);
        local_88 = 0.0;
        local_84 = 0.0;
        lVar7 = *(longlong *)(param_1 + 8);
        local_a4 = param_3 - local_94 * 30.0;
        uVar6 = FUN_1401b4b80();
        FUN_1402a70d8(uVar6,*(undefined8 *)(param_1 + 0xb8),iVar13 % 5,0,&local_a8,&local_98,5,
                      local_res8,*(undefined4 *)(lVar7 + 0x131c),&local_88,0,0);
        iVar13 = iVar13 + 1;
      } while (iVar13 < 6);
    }
    else if (param_4 == 0x7fc) {
      DAT_14040a8ac = DAT_14040a8ac + 0x17;
      local_94 = *(float *)(param_1 + 0x4c);
      local_84 = local_94 * -24.0;
      local_88 = 0.0;
      bVar1 = *(byte *)(lVar7 + 0x60);
      local_98 = *(float *)(param_1 + 0x48);
      local_a8 = *(float *)(*(longlong *)(param_1 + 8) + 0x12ac) * 0.5 * *(float *)(param_1 + 0x48)
                 + param_2;
      local_a4 = (param_3 - local_94 * 16.0) +
                 *(float *)(*(longlong *)(param_1 + 8) + 0x12b0) * 0.5 * local_94;
      fVar15 = (float)FUN_14009045c(3000);
      uVar2 = *(undefined1 *)(lVar7 + 0x61);
      uVar9 = FUN_1401b4b80();
      FUN_1402a70d8(uVar9,uVar6,bVar1 + uVar12 + 1,uVar2,&local_a8,&local_98,2,param_5,fVar15 * 30.0
                    ,&local_88,param_6,0);
    }
  }
  return;
}
