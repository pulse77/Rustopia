
void FUN_1400aada0(longlong param_1)

{
  float *pfVar1;
  byte bVar2;
  longlong *plVar3;
  char cVar4;
  undefined2 uVar5;
  short sVar6;
  int iVar7;
  undefined8 uVar8;
  longlong lVar9;
  ulonglong uVar10;
  float *pfVar11;
  longlong lVar12;
  undefined1 *puVar13;
  undefined1 uVar14;
  longlong *plVar15;
  ulonglong uVar16;
  bool bVar17;
  undefined4 uVar18;
  float fVar19;
  float fVar20;
  float fVar21;
  undefined4 uVar22;
  float fVar23;
  float fVar24;
  float fVar25;
  undefined1 local_res8 [8];
  undefined1 *local_res10;
  undefined1 local_res18 [8];
  float local_198;
  float local_194;
  float local_188;
  float local_184;
  float local_178;
  float local_174;
  float local_168;
  float local_164;
  float local_158;
  float local_154;
  float local_148;
  float local_144;
  float local_138;
  float local_134;
  float local_128;
  float local_124;
  float local_118;
  float local_114;
  undefined1 local_108 [16];
  undefined8 local_f8;
  undefined8 local_f0;
  undefined8 local_e8;
  
  local_e8 = 0xfffffffffffffffe;
  fVar24 = DAT_14040b8b8 - DAT_14040b8c4 * 0.5;
  uVar8 = FUN_1400a2050();
  iVar7 = FUN_140007814(uVar8);
  *(float *)(param_1 + 0x1314) = (float)iVar7 / fVar24;
  DAT_14040a878 = DAT_14040a878 + 250326.0;
  if (0.0 < *(float *)(param_1 + 0x1328)) {
    *(float *)(param_1 + 0x1328) = *(float *)(param_1 + 0x1328) - *(float *)(param_1 + 0x1314);
  }
  uVar16 = 0;
  if ((*(char *)(param_1 + 0x16bc) != '\0') &&
     (*(float *)(param_1 + 0x1328) <= 0.0 && *(float *)(param_1 + 0x1328) != 0.0)) {
    *(undefined1 *)(param_1 + 0x16bc) = 0;
  }
  if (*(float *)(param_1 + 0x1348) <= 0.0) {
    *(undefined4 *)(param_1 + 0x1348) = 0;
  }
  else {
    *(float *)(param_1 + 0x1348) = *(float *)(param_1 + 0x1348) - *(float *)(param_1 + 0x1314);
  }
  if (*(float *)(param_1 + 0x1344) <= 0.0) {
    *(undefined4 *)(param_1 + 0x1344) = 0;
  }
  else {
    *(float *)(param_1 + 0x1344) = *(float *)(param_1 + 0x1344) - *(float *)(param_1 + 0x1314);
  }
  pfVar11 = (float *)(param_1 + 0x132c);
  if (*pfVar11 <= 0.01 && *pfVar11 != 0.01) {
    *pfVar11 = 0.01;
  }
  pfVar1 = (float *)(param_1 + 0x1330);
  if (*pfVar1 <= 0.01 && *pfVar1 != 0.01) {
    *pfVar1 = 0.01;
  }
  if (2.0 < *pfVar11) {
    *pfVar11 = 2.0;
  }
  if (2.0 < *pfVar1) {
    *pfVar1 = 2.0;
  }
  if (*(float *)(param_1 + 0x1334) <= 0.01 && *(float *)(param_1 + 0x1334) != 0.01) {
    *(undefined4 *)(param_1 + 0x1334) = 0x3c23d70a;
  }
  if (*(float *)(param_1 + 0x1338) <= 0.01 && *(float *)(param_1 + 0x1338) != 0.01) {
    *(undefined4 *)(param_1 + 0x1338) = 0x3c23d70a;
  }
  if (2.0 < *(float *)(param_1 + 0x1334)) {
    *(undefined4 *)(param_1 + 0x1334) = 0x40000000;
  }
  if (2.0 < *(float *)(param_1 + 0x1338)) {
    *(undefined4 *)(param_1 + 0x1338) = 0x40000000;
  }
  fVar24 = 2.0;
  cVar4 = FUN_1400d5428(param_1);
  if ((cVar4 != '\0') && (*(char *)(param_1 + 0x1294) == '\x06')) {
    fVar24 = 4.0;
  }
  fVar24 = fVar24 * *(float *)(param_1 + 0x1314);
  FUN_14008e514(pfVar11,*(undefined4 *)(param_1 + 0x1334),fVar24);
  FUN_14008e514(pfVar1,*(undefined4 *)(param_1 + 0x1338),fVar24);
  fVar24 = *(float *)(param_1 + 0x1324) + *(float *)(param_1 + 0x1314);
  *(float *)(param_1 + 0x1324) = fVar24;
  if ((1.1 < fVar24) && (iVar7 = FUN_14008c41c(2), iVar7 != 0)) {
    uVar18 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1324) = uVar18;
  }
  *(undefined8 *)(param_1 + 0x1250) = 0;
  if (*(char *)(param_1 + 0x125f) == '\0') {
    if (*(char *)(param_1 + 0x15e0) == '\0') {
      *(undefined1 *)(param_1 + 0x15e0) = 1;
    }
  }
  else {
    *(undefined1 *)(param_1 + 0x15e0) = 0;
  }
  fVar24 = 0.0;
  if (*(char *)(param_1 + 0x15e0) == '\0') {
    fVar24 = 16.0;
  }
  if (*(char *)(param_1 + 0x15e0) == '\x01') {
    if (((*(longlong *)(param_1 + 0x15d0) == 0) ||
        (*(char *)(*(longlong *)(param_1 + 0x15d0) + 0x188) == '\0')) ||
       (*(short *)(param_1 + 0x1c) != 0x6f8)) {
      fVar24 = -16.0;
    }
    else {
      *(undefined1 *)(param_1 + 0x15e0) = 4;
    }
  }
  cVar4 = *(char *)(param_1 + 0x15e0);
  if (cVar4 == '\x02') {
    fVar24 = -90.0;
  }
  if (cVar4 == '\x03') {
    fVar24 = 48.0;
  }
  if (cVar4 == '\x04') {
    DAT_14040a878 = DAT_14040a878 + 143102.0;
    if ((*(longlong *)(param_1 + 0x15d0) == 0) ||
       (*(char *)(*(longlong *)(param_1 + 0x15d0) + 0x188) == '\0')) {
      *(undefined1 *)(param_1 + 0x15e0) = 1;
    }
    else {
      fVar24 = 24.0;
    }
  }
  cVar4 = *(char *)(param_1 + 0x15e0);
  if (cVar4 == '\x05') {
    fVar24 = -24.0;
  }
  fVar24 = fVar24 * *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x15dc);
  *(float *)(param_1 + 0x15dc) = fVar24;
  if (3.9 < fVar24) {
    *(undefined4 *)(param_1 + 0x15dc) = 0x4079999a;
  }
  if (*(float *)(param_1 + 0x15dc) <= 0.0 && *(float *)(param_1 + 0x15dc) != 0.0) {
    *(undefined4 *)(param_1 + 0x15dc) = 0;
  }
  if ((cVar4 != '\x02') || (0.0 < *(float *)(param_1 + 0x15dc))) {
    if ((cVar4 != '\x03') || (*(float *)(param_1 + 0x15dc) < 3.0)) {
      if ((cVar4 != '\x04') || (*(float *)(param_1 + 0x15dc) < 3.0)) {
        if ((cVar4 == '\x05') && (*(float *)(param_1 + 0x15dc) <= 0.0)) {
          *(undefined1 *)(param_1 + 0x15e0) = 4;
        }
      }
      else {
        *(undefined1 *)(param_1 + 0x15e0) = 5;
      }
    }
    else {
      *(undefined1 *)(param_1 + 0x15e0) = 1;
    }
  }
  else {
    *(undefined1 *)(param_1 + 0x15e0) = 3;
  }
  *(undefined1 *)(param_1 + 0x125c) = 0;
  if ((((*(longlong *)(param_1 + 0x15d0) != 0) && (*(char *)(param_1 + 0x125f) != '\0')) &&
      (lVar9 = FUN_140246228(), lVar9 != 0)) && (uVar10 = FUN_140292ca0(lVar9), (uVar10 & 1) == 0))
  {
    DAT_14040a874 = DAT_14040a874 + 0x3c;
    uVar5 = FUN_140292ca0(lVar9);
    uVar8 = FUN_1400a20d8();
    lVar9 = FUN_140278860(uVar8,uVar5);
    DAT_14040a874 = DAT_14040a874 + 1;
    if (((lVar9 != 0) && (*(int *)(lVar9 + 0x58) - 9U < 2)) && (*(int *)(lVar9 + 0x6c) - 1U < 2)) {
      *(undefined1 *)(param_1 + 0x125c) = 1;
    }
  }
  if (*(char *)(param_1 + 0x1294) == '\x06') {
    *(float *)(param_1 + 0x1250) =
         (*(float *)(param_1 + 0x128c) - *(float *)(param_1 + 0x1230)) +
         *(float *)(param_1 + 0x1250);
    DAT_14040a874 = DAT_14040a874 + 0x2a;
    *(float *)(param_1 + 0x1254) =
         (*(float *)(param_1 + 0x1290) - *(float *)(param_1 + 0x1234)) +
         *(float *)(param_1 + 0x1254);
  }
  fVar24 = (float)FUN_1400ac9f4(param_1,1);
  *(float *)(param_1 + 0x1254) = fVar24 + *(float *)(param_1 + 0x1254);
  if ((*(char *)(param_1 + 0x130d) == '\0') &&
     ((*(char *)(param_1 + 0x1294) != '\t' ||
      (((iVar7 = *(int *)(param_1 + 0x1258), iVar7 != 0x118 && (iVar7 != 0x4e8)) &&
       ((iVar7 != 0x1810 && (iVar7 != 0x191a)))))))) {
    if (*(char *)(param_1 + 0x125c) != '\0') {
      lVar9 = FUN_1401b4b9c();
      fVar24 = *(float *)(lVar9 + 0x160);
      lVar9 = FUN_1401b4b80();
      *(float *)(param_1 + 0x1250) =
           fVar24 / *(float *)(lVar9 + 0x20) + *(float *)(param_1 + 0x1250);
      lVar9 = FUN_1401b4b9c();
      fVar24 = *(float *)(lVar9 + 0x164);
      lVar9 = FUN_1401b4b80();
      *(float *)(param_1 + 0x1254) =
           (fVar24 + 2.0) / *(float *)(lVar9 + 0x24) + *(float *)(param_1 + 0x1254);
    }
    cVar4 = FUN_1400d5f0c(param_1,1);
    if ((cVar4 == '\0') && (*(char *)(param_1 + 0x1294) != '\t')) {
      if (((*(char *)(param_1 + 0x1294) == '\f') &&
          (fVar24 = *(float *)(param_1 + 0x12c4), 180.0 <= fVar24)) && (fVar24 < 330.0)) {
        *(float *)(param_1 + 0x1254) = *(float *)(param_1 + 0x1254) - (330.0 - fVar24) / 25.0;
      }
    }
    else {
      *(float *)(param_1 + 0x1254) = *(float *)(param_1 + 0x1254) - *(float *)(param_1 + 0x12b4);
      DAT_14040a878 = DAT_14040a878 + 8.0;
    }
  }
  if ((*(uint *)(param_1 + 0x1228) >> 10 & 1) != 0) {
    *(float *)(param_1 + 0x1250) = *(float *)(param_1 + 0x1250) * 0.5;
    *(float *)(param_1 + 0x1254) = *(float *)(param_1 + 0x1254) * 0.5;
  }
  plVar15 = *(longlong **)(param_1 + 0x1600);
  uVar10 = (ulonglong)((longlong)*(longlong **)(param_1 + 0x1608) + (7 - (longlong)plVar15)) >> 3;
  if (*(longlong **)(param_1 + 0x1608) < plVar15) {
    uVar10 = uVar16;
  }
  if (uVar10 != 0) {
    do {
      plVar3 = (longlong *)*plVar15;
      DAT_14040a874 = DAT_14040a874 + 0x49;
      if (plVar3 != (longlong *)0x0) {
        plVar3[2] = param_1;
        (**(code **)(*plVar3 + 0xe8))();
      }
      plVar15 = plVar15 + 1;
      uVar16 = uVar16 + 1;
    } while (uVar16 != uVar10);
  }
  if ((*(longlong *)(param_1 + 0x15d0) == 0) ||
     (0x7fffffff < *(uint *)(*(longlong *)(param_1 + 0x15d0) + 0x1bdc))) {
    FUN_140257e14(param_1 + 0x1360,param_1,*(undefined4 *)(param_1 + 0x1314));
  }
  if (0.6 < *(float *)(param_1 + 0x12dc)) {
    *(undefined4 *)(param_1 + 0x12dc) = 0x3f19999a;
  }
  if (0.3 < *(float *)(param_1 + 0x12e0)) {
    *(undefined4 *)(param_1 + 0x12e0) = 0x3e99999a;
  }
  if (0.15 < *(float *)(param_1 + 0x12e4)) {
    *(undefined4 *)(param_1 + 0x12e0) = 0x3e19999a;
  }
  if (2.5 < *(float *)(param_1 + 0x12e8)) {
    *(undefined4 *)(param_1 + 0x12e8) = 0x40200000;
  }
  fVar24 = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x12dc);
  *(float *)(param_1 + 0x12dc) = fVar24;
  if (0.3 < fVar24) {
    *(float *)(param_1 + 0x12dc) = fVar24 - 0.3;
    DAT_14040a878 = DAT_14040a878 + 282286.0;
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  }
  fVar19 = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x12e0);
  *(float *)(param_1 + 0x12e0) = fVar19;
  bVar17 = 0.1 < fVar19;
  if (bVar17) {
    *(float *)(param_1 + 0x12e0) = fVar19 - 0.1;
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  }
  fVar19 = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x12e4);
  *(float *)(param_1 + 0x12e4) = fVar19;
  if (0.05 < fVar19) {
    *(float *)(param_1 + 0x12e4) = fVar19 - 0.05;
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  }
  *(float *)(param_1 + 0x12e8) = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x12e8);
  DAT_14040a874 = DAT_14040a874 + 1;
  fVar21 = *(float *)(param_1 + 0x12e8);
  if (2.0 < fVar21) {
    *(float *)(param_1 + 0x12e8) = fVar21 - 2.0;
    DAT_14040a874 = DAT_14040a874 + 1;
  }
  if (*(float *)(param_1 + 0x12b4) <= -2.0 && *(float *)(param_1 + 0x12b4) != -2.0) {
    *(undefined4 *)(param_1 + 0x12b4) = 0xc0000000;
  }
  if (*(float *)(param_1 + 0x12bc) <= -2.0 && *(float *)(param_1 + 0x12bc) != -2.0) {
    *(undefined4 *)(param_1 + 0x12bc) = 0xc0000000;
  }
  if (1.0 < *(float *)(param_1 + 0x12b4)) {
    *(undefined4 *)(param_1 + 0x12b4) = 0x3f800000;
  }
  if (1.0 <= *(float *)(param_1 + 0x12bc)) {
    *(undefined4 *)(param_1 + 0x12bc) = 0x3f800000;
  }
  if (0.0 < *(float *)(param_1 + 0x12f0)) {
    *(float *)(param_1 + 0x12f0) = *(float *)(param_1 + 0x12f0) - *(float *)(param_1 + 0x1314);
  }
  if ((*(float *)(param_1 + 0x1238) == 0.0) && (*(float *)(param_1 + 0x123c) == 0.0)) {
    if (*(float *)(param_1 + 0x1310) <= 2.0 && *(float *)(param_1 + 0x1310) != 2.0) {
      lVar9 = FUN_1400b91e0(param_1);
      DAT_14040a874 = DAT_14040a874 + 1;
      if (lVar9 != 0) {
        uVar5 = FUN_140292ca0(lVar9);
        cVar4 = FUN_14027ba8c(uVar5);
        if ((cVar4 != '\0') &&
           (fVar20 = *(float *)(param_1 + 0x1310) + *(float *)(param_1 + 0x1314),
           *(float *)(param_1 + 0x1310) = fVar20, 2.0 <= fVar20)) {
          *(undefined1 *)(param_1 + 0x130d) = 1;
        }
      }
    }
  }
  else {
    *(undefined4 *)(param_1 + 0x1310) = 0;
    *(undefined1 *)(param_1 + 0x130d) = 0;
  }
  if (DAT_14040a878 < 16.3287) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  if ((*(float *)(param_1 + 0x1238) != 0.0) || (uVar14 = 1, *(float *)(param_1 + 0x123c) != 0.0)) {
    uVar14 = 0;
  }
  FUN_1400d4634(param_1,uVar14,*(undefined1 *)(param_1 + 0x130d),*(undefined1 *)(param_1 + 0x125f));
  FUN_1400d4aac(param_1,uVar14,*(undefined1 *)(param_1 + 0x130d),*(undefined1 *)(param_1 + 0x125f));
  FUN_1400d4b78(param_1,uVar14,*(undefined1 *)(param_1 + 0x130d),*(undefined1 *)(param_1 + 0x125f));
  DAT_14040a874 = DAT_14040a874 + 0x43;
  FUN_1400cf6dc(param_1);
  cVar4 = FUN_1400d5f0c(param_1,1);
  if ((cVar4 == '\0') && (*(char *)(param_1 + 0x1294) != '\f')) {
    fVar20 = *(float *)(param_1 + 0x1238);
    if (0.0 <= fVar20) {
      if (0.0 < fVar20) {
        fVar20 = fVar20 * *(float *)(param_1 + 0x1314) * 3.0;
        uVar18 = 0x42b40000;
        goto LAB_1400ab841;
      }
    }
    else {
      fVar20 = fVar20 * *(float *)(param_1 + 0x1314) * -3.0;
      uVar18 = 0x43870000;
LAB_1400ab841:
      FUN_14008bba4(param_1 + 0x131c,uVar18,fVar20);
    }
    if (*(float *)(param_1 + 0x123c) < 0.0) {
      FUN_14008bba4(param_1 + 0x131c,0,
                    *(float *)(param_1 + 0x123c) * *(float *)(param_1 + 0x1314) * -6.0);
    }
    if (0.0 < *(float *)(param_1 + 0x123c)) {
      FUN_14008bba4(param_1 + 0x131c,0x43340000,
                    *(float *)(param_1 + 0x123c) * *(float *)(param_1 + 0x1314) * 6.0);
    }
    fVar20 = 0.0;
  }
  else {
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    fVar20 = *(float *)(param_1 + 0x129c) * 360.0;
    for (fVar20 = fVar20 + fVar20; 360.0 <= fVar20; fVar20 = fVar20 + -360.0) {
    }
    for (; fVar20 < 0.0; fVar20 = fVar20 + 360.0) {
    }
  }
  FUN_14008bba4(param_1 + 0x131c,fVar20,*(float *)(param_1 + 0x1314) * 300.0);
  if (1 < (byte)(*(char *)(param_1 + 0x1294) - 4U)) {
    DAT_14040a878 = DAT_14040a878 + 195988.0;
    *(undefined4 *)(param_1 + 0x12a4) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x12a0) = 0x3f800000;
    if (*(int *)(param_1 + 0x16e4) != -1) {
      lVar9 = FUN_1401b4b9c();
      puVar13 = (undefined1 *)
                ((longlong)*(int *)(param_1 + 0x16e4) * 0x1c8 + *(longlong *)(lVar9 + 0xe8));
      *puVar13 = 0;
      *(undefined4 *)(puVar13 + 0x60) = 0;
      *(undefined4 *)(puVar13 + 0x68) = 0;
      FUN_14019951c();
      DAT_14040a874 = DAT_14040a874 + 0x48;
      *(undefined4 *)(param_1 + 0x16e4) = 0xffffffff;
    }
  }
  bVar2 = *(byte *)(param_1 + 0x1294);
  if (bVar2 < 0xe) {
    if (bVar2 == 0xd) {
      FUN_1400c285c(param_1);
      goto LAB_1400abbd5;
    }
    if (bVar2 < 8) {
      if (bVar2 == 7) {
        FUN_1400c0fd4(param_1);
        goto LAB_1400abbd5;
      }
      if (bVar2 == 1) {
        FUN_1400bfff0(param_1);
        goto LAB_1400abbd5;
      }
      if (bVar2 == 2) {
        FUN_1400bf68c(param_1);
        goto LAB_1400abbd5;
      }
      if (bVar2 == 3) {
        FUN_1400bf9ec(param_1);
        goto LAB_1400abbd5;
      }
      if (bVar2 == 4) {
        FUN_1400b9764(param_1,bVar17);
        goto LAB_1400abbd5;
      }
      if (bVar2 == 5) {
        FUN_1400bfb88(param_1);
        goto LAB_1400abbd5;
      }
      if (bVar2 == 6) {
        FUN_1400d5874(param_1);
        iVar7 = FUN_1402d3d58();
        if (iVar7 % 100 == 0x56) {
          DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
        }
        goto LAB_1400abbd5;
      }
    }
    else {
      if (bVar2 == 8) {
        FUN_1400c10f0(param_1);
        goto LAB_1400abbd5;
      }
      if (bVar2 == 9) {
        FUN_1400c2bf0(param_1);
        goto LAB_1400abbd5;
      }
      if (bVar2 == 10) {
        FUN_1400c2e54(param_1);
        goto LAB_1400abbd5;
      }
      if (bVar2 == 0xb) {
        FUN_1400c3588(param_1);
        goto LAB_1400abbd5;
      }
      if (bVar2 == 0xc) {
        FUN_1400c2628(param_1);
        goto LAB_1400abbd5;
      }
    }
  }
  else if (bVar2 < 0x15) {
    if (bVar2 == 0x14) {
      FUN_1400c3e54(param_1);
      if (DAT_14040a878 < 92.6686) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      goto LAB_1400abbd5;
    }
    if (bVar2 == 0xf) {
      FUN_1400c3724(param_1);
      goto LAB_1400abbd5;
    }
    if (bVar2 == 0x10) {
      FUN_1400c3a44(param_1);
      goto LAB_1400abbd5;
    }
    if (bVar2 == 0x11) {
      FUN_1400bdc80(param_1);
      goto LAB_1400abbd5;
    }
    if (bVar2 == 0x12) {
      FUN_1400c3084(param_1);
      DAT_14040a874 = DAT_14040a874 + 1;
      goto LAB_1400abbd5;
    }
    if (bVar2 == 0x13) {
      FUN_1400c3c1c(param_1);
      goto LAB_1400abbd5;
    }
  }
  else {
    if (bVar2 == 0x15) {
      FUN_1400c45d8(param_1);
      goto LAB_1400abbd5;
    }
    if (bVar2 == 0x16) {
      FUN_1400c4748(param_1);
      goto LAB_1400abbd5;
    }
    if (bVar2 == 0x17) {
      FUN_1400c4120(param_1);
      goto LAB_1400abbd5;
    }
    if (bVar2 == 0x18) {
      FUN_1400c329c(param_1);
      goto LAB_1400abbd5;
    }
    if (bVar2 == 0x19) {
      FUN_1400d5f8c(param_1);
      goto LAB_1400abbd5;
    }
  }
  FUN_1400bf0d4(param_1);
LAB_1400abbd5:
  if ((0x19 < *(byte *)(param_1 + 0x1294)) ||
     ((0x3048d00U >> (*(byte *)(param_1 + 0x1294) & 0x1f) & 1) == 0)) {
    *(undefined8 *)(param_1 + 0x12ac) = 0;
  }
  if ((*(char *)(param_1 + 0x1261) != '\0') && (*(char *)(param_1 + 0x12d0) == '\0')) {
    if (*(char *)(param_1 + 0x1267) == '\0') {
      *(undefined1 *)(param_1 + 0x12d0) = 0x1c;
      DAT_14040a874 = DAT_14040a874 + 0x20;
    }
    else {
      *(byte *)(param_1 + 0x12d0) = -(*(short *)(param_1 + 0x16) != 0x1b54) & 8;
    }
  }
  *(float *)(param_1 + 0x12d4) = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x12d4);
  if ((*(short *)(param_1 + 0x1a) == 0xce4) &&
     ((0x19 < *(byte *)(param_1 + 0x1294) ||
      ((0x2001120U >> (*(byte *)(param_1 + 0x1294) & 0x1f) & 1) == 0)))) {
    *(undefined4 *)(param_1 + 0x12c4) = 0x435c0000;
  }
  if (0.0 < *(float *)(param_1 + 0x1318)) {
    *(float *)(param_1 + 0x1318) = *(float *)(param_1 + 0x1318) - *(float *)(param_1 + 0x1314);
  }
  FUN_1400c50c4(param_1,0.3 < fVar24,bVar17,2.0 < fVar21,0.05 < fVar19);
  if (((*(char *)(param_1 + 0x1294) == '\x06') &&
      (((*(short *)(param_1 + 0x1c) == 0x48e || (*(short *)(param_1 + 0x1c) == 0xc28)) &&
       (*(float *)(param_1 + 0x129c) <= 1.0 && *(float *)(param_1 + 0x129c) != 1.0)))) &&
     (*(char *)(param_1 + 0x125e) == '\0')) {
    DAT_14040a878 = DAT_14040a878 + 2.0;
    if (0.5 < *(float *)(param_1 + 0x12d4)) {
      *(undefined4 *)(param_1 + 0x12d4) = 0x3f000000;
    }
    while (0.05 <= *(float *)(param_1 + 0x12d4)) {
      *(float *)(param_1 + 0x12d4) = *(float *)(param_1 + 0x12d4) - 0.05;
      if (*(char *)(param_1 + 0x1266) == '\0') {
        lVar9 = FUN_1401b4b9c();
        bVar17 = *(short *)(param_1 + 0x1c) == 0xc28;
        uVar18 = FUN_14008c478(bVar17,0x43ca8000);
        fVar19 = (float)FUN_14008c478();
        fVar24 = *(float *)(param_1 + 0x1244);
        fVar21 = (float)FUN_14008c478();
        FUN_14019a410(lVar9 + 200,0x33,fVar21 + *(float *)(param_1 + 0x1240),fVar19 + fVar24,uVar18,
                      (float)bVar17,0,0);
      }
    }
  }
  if (*(char *)(param_1 + 0x1294) == '\x06') {
    if (((*(short *)(param_1 + 0x1c) == 0x68a) || (*(short *)(param_1 + 0x1c) == 0xc20)) ||
       (*(short *)(param_1 + 0x10) == 0x12d4)) {
      if (DAT_14040a878 < 111.611) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      if ((*(float *)(param_1 + 0x129c) <= 1.0 && *(float *)(param_1 + 0x129c) != 1.0) &&
         (*(char *)(param_1 + 0x125e) == '\0')) {
        if (0.5 < *(float *)(param_1 + 0x12d4)) {
          *(undefined4 *)(param_1 + 0x12d4) = 0x3f000000;
        }
        fVar24 = *(float *)(param_1 + 0x12d4);
        while (0.05 <= fVar24) {
          DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
          *(float *)(param_1 + 0x12d4) = *(float *)(param_1 + 0x12d4) - 0.05;
          if (*(char *)(param_1 + 0x1266) == '\0') {
            lVar9 = FUN_1401b4b9c();
            uVar18 = FUN_14008c478();
            fVar19 = (float)FUN_14008c478();
            fVar24 = *(float *)(param_1 + 0x1244);
            fVar21 = (float)FUN_14008c478();
            FUN_14019a410(lVar9 + 200,0x2b,fVar21 + *(float *)(param_1 + 0x1240),fVar19 + fVar24,
                          uVar18,0x41a00000,0,0);
            DAT_14040a874 = DAT_14040a874 + 8;
          }
          fVar24 = *(float *)(param_1 + 0x12d4);
        }
      }
      if ((((1.0 <= *(float *)(param_1 + 0x129c)) && (*(short *)(param_1 + 0x10) == 0x12d4)) &&
          (*(char *)(param_1 + 0x125e) == '\0')) &&
         ((*(char *)(param_1 + 0x1266) == '\0' && (*(longlong *)(param_1 + 0x15d0) != 0)))) {
        if (0.5 < *(float *)(param_1 + 0x12d4)) {
          *(undefined4 *)(param_1 + 0x12d4) = 0x3f000000;
        }
        fVar24 = *(float *)(param_1 + 0x12d4);
        while (0.05 <= fVar24) {
          *(float *)(param_1 + 0x12d4) = *(float *)(param_1 + 0x12d4) - 0.05;
          uVar18 = *(undefined4 *)(*(longlong *)(param_1 + 0x15d0) + 0x30c);
          lVar9 = FUN_1400a6e70();
          lVar9 = FUN_14029f3c4(*(longlong *)(lVar9 + 0x128) + 0x10,uVar18);
          DAT_14040a878 = DAT_14040a878 + 167100.0;
          if ((lVar9 == 0) || (sVar6 = FUN_140292ca0(lVar9), sVar6 != 0x19a)) {
            local_res10 = local_108;
            local_f0 = 0xf;
            local_f8 = 0;
            local_108[0] = 0;
            FUN_140004e60(local_108,"",0);
            lVar9 = FUN_1400a6e70();
            pfVar11 = (float *)FUN_14029ae54(*(undefined8 *)(lVar9 + 0x128),local_res18);
          }
          else {
            pfVar11 = (float *)FUN_14028f8e4(lVar9,local_res8);
          }
          fVar24 = *(float *)(param_1 + 0x129c) - 1.0;
          fVar19 = ((*pfVar11 + 16.0) - *(float *)(param_1 + 0x16d4)) * fVar24 +
                   *(float *)(param_1 + 0x16d4);
          fVar24 = ((pfVar11[1] + 16.0) - *(float *)(param_1 + 0x16d8)) * fVar24 +
                   *(float *)(param_1 + 0x16d8);
          iVar7 = FUN_14008c41c(2);
          if (iVar7 == 0) {
            lVar9 = FUN_1401b4b9c();
            uVar18 = FUN_14008c478();
            FUN_14019a410(lVar9 + 200,0x2b,fVar19,fVar24,uVar18,0x41200000,0,0);
            if (DAT_14040a878 < 151.433) {
              DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
            }
          }
          lVar9 = FUN_1401b4b9c();
          FUN_14019a410(lVar9 + 200,2,fVar19,fVar24,0x40000000,0x40000000,0,0);
          local_198 = fVar19;
          local_194 = fVar24;
          lVar9 = FUN_1401b4b9c();
          lVar9 = FUN_14029f384(*(longlong *)(lVar9 + 8) + 0x10,&local_198);
          if ((lVar9 != 0) && (DAT_14040a878 = DAT_14040a878 + 9.0, 0.0 < *(float *)(lVar9 + 0x40)))
          {
            *(undefined4 *)(lVar9 + 0x40) = 0x3ecccccd;
            *(undefined4 *)(lVar9 + 0x44) = 0x3f266666;
            DAT_14040a874 = DAT_14040a874 + 1;
            DAT_14040a878 = DAT_14040a878 + 248387.0;
            fVar21 = fVar19 - 32.0;
            fVar20 = fVar24 - 32.0;
            local_188 = fVar21;
            local_184 = fVar20;
            lVar9 = FUN_1401b4b9c();
            lVar9 = FUN_14029f384(*(longlong *)(lVar9 + 8) + 0x10,&local_188);
            if (lVar9 != 0) {
              *(float *)(lVar9 + 0x40) = *(float *)(lVar9 + 0x40) * 0.8;
              DAT_14040a874 = DAT_14040a874 + 1;
              *(float *)(lVar9 + 0x44) = *(float *)(lVar9 + 0x44) * 0.9;
            }
            local_178 = fVar21;
            local_174 = fVar24 + 0.0;
            lVar9 = FUN_1401b4b9c();
            lVar9 = FUN_14029f384(*(longlong *)(lVar9 + 8) + 0x10,&local_178);
            if (lVar9 != 0) {
              *(float *)(lVar9 + 0x40) = *(float *)(lVar9 + 0x40) * 0.65;
              *(float *)(lVar9 + 0x44) = *(float *)(lVar9 + 0x44) * 0.8;
              DAT_14040a874 = DAT_14040a874 + 0x35;
            }
            fVar25 = fVar24 + 32.0;
            local_168 = fVar21;
            local_164 = fVar25;
            lVar9 = FUN_1401b4b9c();
            lVar9 = FUN_14029f384(*(longlong *)(lVar9 + 8) + 0x10,&local_168);
            if (lVar9 != 0) {
              *(float *)(lVar9 + 0x40) = *(float *)(lVar9 + 0x40) * 0.8;
              *(float *)(lVar9 + 0x44) = *(float *)(lVar9 + 0x44) * 0.9;
            }
            local_158 = fVar19 + 0.0;
            local_154 = fVar20;
            lVar9 = FUN_1401b4b9c();
            lVar9 = FUN_14029f384(*(longlong *)(lVar9 + 8) + 0x10,&local_158);
            DAT_14040a874 = DAT_14040a874 + 1;
            if (lVar9 != 0) {
              *(float *)(lVar9 + 0x40) = *(float *)(lVar9 + 0x40) * 0.65;
              *(float *)(lVar9 + 0x44) = *(float *)(lVar9 + 0x44) * 0.8;
            }
            local_148 = fVar19 + 0.0;
            local_144 = fVar25;
            lVar9 = FUN_1401b4b9c();
            lVar9 = FUN_14029f384(*(longlong *)(lVar9 + 8) + 0x10,&local_148);
            DAT_14040a874 = DAT_14040a874 + 0x53;
            if (lVar9 != 0) {
              *(float *)(lVar9 + 0x40) = *(float *)(lVar9 + 0x40) * 0.65;
              *(float *)(lVar9 + 0x44) = *(float *)(lVar9 + 0x44) * 0.8;
            }
            fVar19 = fVar19 + 32.0;
            local_138 = fVar19;
            local_134 = fVar20;
            lVar9 = FUN_1401b4b9c();
            lVar9 = FUN_14029f384(*(longlong *)(lVar9 + 8) + 0x10,&local_138);
            DAT_14040a878 = DAT_14040a878 + 22483.4;
            if (lVar9 != 0) {
              DAT_14040a874 = DAT_14040a874 + 1;
              *(float *)(lVar9 + 0x40) = *(float *)(lVar9 + 0x40) * 0.8;
              *(float *)(lVar9 + 0x44) = *(float *)(lVar9 + 0x44) * 0.9;
            }
            local_128 = fVar19;
            local_124 = fVar24 + 0.0;
            lVar9 = FUN_1401b4b9c();
            lVar9 = FUN_14029f384(*(longlong *)(lVar9 + 8) + 0x10,&local_128);
            if (lVar9 != 0) {
              *(float *)(lVar9 + 0x40) = *(float *)(lVar9 + 0x40) * 0.65;
              *(float *)(lVar9 + 0x44) = *(float *)(lVar9 + 0x44) * 0.8;
            }
            local_118 = fVar19;
            local_114 = fVar25;
            lVar9 = FUN_1401b4b9c();
            lVar9 = FUN_14029f384(*(longlong *)(lVar9 + 8) + 0x10,&local_118);
            if (lVar9 != 0) {
              *(float *)(lVar9 + 0x40) = *(float *)(lVar9 + 0x40) * 0.8;
              *(float *)(lVar9 + 0x44) = *(float *)(lVar9 + 0x44) * 0.9;
              DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
            }
          }
          fVar24 = *(float *)(param_1 + 0x12d4);
        }
      }
    }
    if ((((*(char *)(param_1 + 0x1294) == '\x06') && (*(short *)(param_1 + 0x1c) == 0x78e)) &&
        (DAT_14040a878 = DAT_14040a878 + 3.0,
        *(float *)(param_1 + 0x129c) <= 1.0 && *(float *)(param_1 + 0x129c) != 1.0)) &&
       (*(char *)(param_1 + 0x125e) == '\0')) {
      if (0.5 < *(float *)(param_1 + 0x12d4)) {
        *(undefined4 *)(param_1 + 0x12d4) = 0x3f000000;
      }
      while (0.05 <= *(float *)(param_1 + 0x12d4)) {
        *(float *)(param_1 + 0x12d4) = *(float *)(param_1 + 0x12d4) - 0.05;
        if (*(char *)(param_1 + 0x1266) == '\0') {
          lVar9 = FUN_1401b4b9c();
          uVar18 = FUN_14008c478();
          fVar19 = (float)FUN_14008c478();
          fVar24 = *(float *)(param_1 + 0x1244);
          fVar21 = (float)FUN_14008c478();
          FUN_14019a410(lVar9 + 200,99,fVar21 + *(float *)(param_1 + 0x1240),fVar19 + fVar24,uVar18,
                        0x41a00000,0,0);
        }
      }
    }
  }
  if (((*(char *)(param_1 + 0x1294) == '\x06') && (*(short *)(param_1 + 0x1c) == 0x790)) &&
     ((*(float *)(param_1 + 0x129c) <= 1.0 && *(float *)(param_1 + 0x129c) != 1.0 &&
      (*(char *)(param_1 + 0x125e) == '\0')))) {
    if (0.5 < *(float *)(param_1 + 0x12d4)) {
      *(undefined4 *)(param_1 + 0x12d4) = 0x3f000000;
      DAT_14040a878 = DAT_14040a878 + 252106.0;
    }
    while (0.05 <= *(float *)(param_1 + 0x12d4)) {
      DAT_14040a878 = DAT_14040a878 + 262718.0;
      *(float *)(param_1 + 0x12d4) = *(float *)(param_1 + 0x12d4) - 0.05;
      if (*(char *)(param_1 + 0x1266) == '\0') {
        DAT_14040a874 = DAT_14040a874 + 1;
        lVar9 = FUN_1401b4b9c();
        uVar18 = FUN_14008c478();
        uVar22 = FUN_14008c478();
        fVar19 = (float)FUN_14008c478();
        fVar24 = *(float *)(param_1 + 0x1244);
        fVar21 = (float)FUN_14008c478();
        FUN_14019a410(lVar9 + 200,100,fVar21 + *(float *)(param_1 + 0x1240),fVar19 + fVar24,uVar22,
                      uVar18,0,0);
      }
    }
  }
  if (*(char *)(param_1 + 0x16d0) != '\0') {
    if (*(short *)(param_1 + 0x10) == 0x12d4) {
      fVar24 = *(float *)(param_1 + 0x1240);
      fVar19 = *(float *)(param_1 + 0x1244);
      fVar21 = *(float *)(param_1 + 0x124c);
      fVar20 = floorf((*(float *)(param_1 + 0x1248) - fVar24) * 0.5 + fVar24);
      fVar21 = floorf((fVar21 - fVar19) * 0.5 + fVar19);
      lVar9 = 0x10;
      do {
        lVar12 = FUN_1401b4b9c();
        uVar18 = FUN_14008c478();
        fVar25 = (float)FUN_14008c478();
        fVar23 = (float)FUN_14008c478();
        FUN_14019a410(lVar12 + 200,0x2b,fVar23 + fVar24,fVar25 + fVar19,uVar18,0x41a00000,0,0);
        lVar9 = lVar9 + -1;
      } while (lVar9 != 0);
      lVar9 = FUN_1401b4b9c();
      FUN_14019a410(lVar9 + 200,1,fVar20,fVar21,0,0x3f800000,0,0);
    }
    *(undefined1 *)(param_1 + 0x16d0) = 0;
    DAT_14040a874 = DAT_14040a874 + 1;
  }
  uVar18 = FUN_14008c4c4();
  *(undefined4 *)(param_1 + 0x1620) = uVar18;
  if (*(char *)(*(longlong *)(param_1 + 0x15d0) + 0x31e) == '\x05') {
    FUN_1400c4c08(param_1);
    DAT_14040a874 = DAT_14040a874 + 0x26;
  }
  return;
}

