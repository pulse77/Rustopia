void FUN_1400eb55c(longlong param_1,float param_2,float param_3,int param_4,uint param_5,
                  undefined1 param_6)

{
  undefined1 uVar1;
  byte bVar2;
  uint uVar3;
  longlong *plVar4;
  float fVar5;
  bool bVar6;
  uint uVar7;
  undefined4 uVar8;
  undefined8 uVar9;
  longlong lVar10;
  longlong lVar11;
  longlong lVar12;
  longlong *plVar13;
  ulonglong uVar14;
  ulonglong uVar15;
  uint uVar16;
  int iVar17;
  int iVar18;
  float fVar19;
  longlong local_b0;
  float local_a8;
  float local_a4;
  float local_98;
  float local_94;
  float local_88;
  float local_84;

  uVar14 = 0;
  lVar10 = *(longlong *)(param_1 + 8);
  if ((*(char *)(lVar10 + 0x125e) == '\0') && (param_4 != 0)) {
    plVar13 = *(longlong **)(lVar10 + 0x1600);
    bVar6 = false;
    uVar15 = (ulonglong)((longlong)*(longlong **)(lVar10 + 0x1608) + (7 - (longlong)plVar13)) >> 3;
    if (*(longlong **)(lVar10 + 0x1608) < plVar13) {
      uVar15 = uVar14;
    }
    if (uVar15 != 0) {
      do {
        plVar4 = (longlong *)*plVar13;
        if (*(int *)((longlong)plVar4 + 0x1c) == param_4) {
          DAT_14040a8ac = DAT_14040a8ac + 0xc;
          (**(code **)(*plVar4 + 0xb8))(plVar4,param_2,param_3,param_4,param_5,param_6);
          bVar6 = true;
        }
        plVar13 = plVar13 + 1;
        uVar14 = uVar14 + 1;
      } while (uVar14 != uVar15);
      if (bVar6) {
        return;
      }
    }
    uVar16 = 0;
    uVar9 = FUN_1400a6ea0();
    lVar10 = FUN_1402a5bcc(uVar9,(longlong)param_4 & 0xffff,0);
    DAT_14040a8b0 = DAT_14040a8b0 + 4.0;
    lVar11 = FUN_1400a20d8();
    lVar11 = (longlong)param_4 * 0x378 + *(longlong *)(lVar11 + 8);
    DAT_14040a8ac = DAT_14040a8ac + 1;
    iVar17 = *(int *)(*(longlong *)(param_1 + 8) + 0x1220);
    uVar7 = param_5;
    if ((iVar17 != 0) && (0xe0 < (param_5 & 0xff))) {
      uVar7 = FUN_1400905d4(param_5,iVar17,0x3f800000);
    }
    if ((*(uint *)(lVar11 + 0x58) < 0x11) &&
       ((0x10090U >> (*(uint *)(lVar11 + 0x58) & 0x1f) & 1) != 0)) {
      lVar12 = FUN_1400a2050();
      uVar16 = *(uint *)(lVar12 + 0x2ec) / 200 & 1;
    }
    uVar3 = *(uint *)(lVar11 + 0x58);
    if ((uVar3 == 0xc) || (uVar3 == 0x11)) {
      param_3 = param_3 + *(float *)(param_1 + 0x4c) * 16.0;
    }
    if (uVar3 - 0x2f < 2) {
      param_3 = param_3 + *(float *)(param_1 + 0x4c) * 10.0;
    }
    local_b0 = lVar10;
    if (((uVar3 < 0x28) && ((0xc008500000U >> ((longlong)(int)uVar3 & 0x3fU) & 1) != 0)) &&
       (0xe0 < (param_5 & 0xff))) {
      uVar9 = FUN_1400a20d8();
      local_b0 = FUN_140278860(uVar9,param_4 + 1);
      DAT_14040a8ac = DAT_14040a8ac + 1;
      uVar7 = FUN_1400905d4(*(undefined4 *)(local_b0 + 0xc4),param_5,0x3f800000);
      iVar17 = *(int *)(*(longlong *)(param_1 + 8) + 0x1220);
      if (iVar17 != 0) {
        uVar7 = FUN_1400905d4(uVar7,iVar17,0x3f800000);
      }
    }
    if ((1 < *(int *)(param_1 + 0x3c)) && (0xe0 < (uVar7 & 0xff))) {
      uVar7 = 0xff00ff;
    }
    if ((*(int *)(lVar11 + 0x58) == 0x19) && (0xe0 < (param_5 & 0xff))) {
      uVar8 = FUN_1400d9bdc((int)(float)*(int *)(lVar11 + 0x10c));
      uVar7 = FUN_1400905d4(uVar8,uVar7,0x3f800000);
    }
    lVar12 = *(longlong *)(param_1 + 8);
    if ((*(int *)(lVar12 + 0x15e4) != 0) && (0xe0 < (uVar7 & 0xff))) {
      uVar7 = *(uint *)(lVar12 + 0x15ec);
    }
    if (param_4 == 0x1472) {
      uVar16 = *(uint *)(lVar12 + 0x161c);
    }
    local_94 = *(float *)(param_1 + 0x4c);
    local_98 = *(float *)(param_1 + 0x48);
    local_a8 = 0.0;
    local_a4 = 0.0;
    uVar1 = *(undefined1 *)(lVar11 + 0x61);
    bVar2 = *(byte *)(lVar11 + 0x60);
    local_88 = *(float *)(lVar12 + 0x12ac) * 0.5 * local_98 + param_2;
    local_84 = *(float *)(lVar12 + 0x12b0) * 0.5 * local_94 + (param_3 - local_94 * 16.0);
    uVar9 = FUN_1401b4b80();
    FUN_1402a70d8(uVar9,lVar10,bVar2 + uVar16,uVar1,&local_88,&local_98,2,uVar7,0,&local_a8,param_6,
                  0);
    if (((*(uint *)(lVar11 + 0x58) < 0x28) &&
        ((0xc008500000U >> ((longlong)*(int *)(lVar11 + 0x58) & 0x3fU) & 1) != 0)) &&
       (0xe0 < (byte)param_5)) {
      uVar8 = FUN_1400905d4(*(undefined4 *)(local_b0 + 200),param_5,0x3f800000);
      iVar17 = *(int *)(*(longlong *)(param_1 + 8) + 0x1220);
      if (iVar17 != 0) {
        uVar8 = FUN_1400905d4(uVar8,iVar17,0x3f800000);
      }
      uVar16 = uVar16 + 1;
      if ((1 < *(int *)(param_1 + 0x3c)) && (0xe0 < (byte)uVar8)) {
        uVar8 = 0xff00ff;
      }
      local_94 = *(float *)(param_1 + 0x4c);
      local_98 = *(float *)(param_1 + 0x48);
      local_88 = 0.0;
      local_84 = 0.0;
      uVar1 = *(undefined1 *)(lVar11 + 0x61);
      bVar2 = *(byte *)(lVar11 + 0x60);
      local_a8 = *(float *)(*(longlong *)(param_1 + 8) + 0x12ac) * 0.5 * local_98 + param_2;
      local_a4 = (param_3 - local_94 * 16.0) +
                 *(float *)(*(longlong *)(param_1 + 8) + 0x12b0) * 0.5 * local_94;
      uVar9 = FUN_1401b4b80();
      FUN_1402a70d8(uVar9,lVar10,bVar2 + uVar16,uVar1,&local_a8,&local_98,2,uVar8,0,&local_88,
                    param_6,0);
    }
    if ((param_4 == 0x1070) && (0xe0 < (byte)param_5)) {
      *(undefined4 *)(lVar10 + 0x3c) = 1;
      iVar18 = 800;
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      iVar17 = 0;
      do {
        uVar9 = FUN_1400a2050();
        uVar8 = FUN_1400077e8(uVar9);
        uVar8 = FUN_140008a88(uVar8);
        fVar19 = (float)FUN_140091658(iVar18,uVar8);
        DAT_14040a8ac = DAT_14040a8ac + 0xc;
        DAT_14040a8b0 = DAT_14040a8b0 + 183699.0;
        fVar19 = fVar19 * 0.25 + 0.2;
        if (0.0 < fVar19) {
          local_94 = *(float *)(param_1 + 0x4c);
          local_98 = *(float *)(param_1 + 0x48);
          local_88 = 0.0;
          local_84 = 0.0;
          uVar1 = *(undefined1 *)(lVar11 + 0x61);
          bVar2 = *(byte *)(lVar11 + 0x60);
          local_a8 = *(float *)(*(longlong *)(param_1 + 8) + 0x12ac) * 0.5 * local_98 + param_2;
          fVar5 = 1.0;
          if (fVar19 <= 1.0) {
            fVar5 = fVar19;
          }
          local_a4 = (param_3 - (fVar19 * 3.0 + 16.0) * local_94) +
                     *(float *)(*(longlong *)(param_1 + 8) + 0x12b0) * 0.5 * local_94;
          uVar9 = FUN_1401b4b80();
          FUN_1402a70d8(uVar9,lVar10,(uint)bVar2 + iVar17 + uVar16 + 1,uVar1,&local_a8,&local_98,2,
                        -0x100 - (int)(fVar5 * -255.0),0,&local_88,param_6,0);
        }
        iVar17 = iVar17 + 1;
        iVar18 = iVar18 + 300;
      } while (iVar18 < 0x578);
      *(undefined4 *)(lVar10 + 0x3c) = 2;
    }
  }
  return;
}
