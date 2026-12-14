
ulonglong FUN_1400b9764(longlong param_1,char param_2)

{
  float *pfVar1;
  undefined2 uVar2;
  byte bVar3;
  ushort uVar4;
  int iVar5;
  uint uVar6;
  longlong lVar7;
  undefined8 uVar8;
  ulonglong uVar9;
  float *pfVar10;
  bool bVar11;
  bool bVar12;
  undefined4 uVar13;
  undefined4 uVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  float local_res8;
  float local_resc;
  float local_res18;
  float local_res1c;
  float local_c8;
  float local_c4;
  float local_b8;
  float local_b4;

  if (DAT_14040a878 < 175.519) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  if (*(short *)(param_1 + 0x18) == 0x10c0) {
    uVar9 = 0x1b;
  }
  else {
    uVar9 = (ulonglong)*(uint *)(param_1 + 0x1284);
    if (*(short *)(param_1 + 0x1a) == 0x12e8) {
      uVar9 = 0x4e;
    }
  }
  bVar3 = *(byte *)(param_1 + 0x1226) & 1;
  if (((bVar3 != 0) && ((int)uVar9 != 0x12)) && ((int)uVar9 != 0x48)) {
    uVar9 = 0;
  }
  if ((((param_2 != '\0') &&
       ((*(short *)(param_1 + 0x20) == 0x11ee || (*(short *)(param_1 + 0x20) == 0x1874)))) &&
      ((int)uVar9 != 0x12)) &&
     (((bVar3 == 0 && (*(char *)(param_1 + 0x1266) == '\0')) &&
      (*(short *)(param_1 + 0x18) != 0x10c0)))) {
    DAT_14040a874 = DAT_14040a874 + 1;
    fVar17 = 0.0;
    fVar16 = (*(float *)(param_1 + 0x1248) + *(float *)(param_1 + 0x1240)) * 0.5;
    if (*(short *)(param_1 + 0x20) == 0x11ee) {
      fVar17 = *(float *)(param_1 + 0x124c) - 40.0;
      iVar5 = FUN_1402d3d58();
      if (iVar5 % 100 == 0x5f) {
        DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
      }
    }
    else if (*(short *)(param_1 + 0x20) == 0x1874) {
      DAT_14040a878 = DAT_14040a878 + 4.0;
      fVar17 = *(float *)(param_1 + 0x124c) - 12.0;
    }
    if (*(char *)(param_1 + 0x1265) == '\0') {
      fVar16 = fVar16 + 4.0;
    }
    else {
      fVar16 = fVar16 + -4.0;
    }
    local_b8 = *(float *)(param_1 + 0x12fc);
    local_b4 = *(float *)(param_1 + 0x1300);
    local_c8 = fVar16;
    local_c4 = fVar17;
    uVar13 = FUN_14008bb6c(&local_b8,&local_c8);
    local_res8 = fVar16 - *(float *)(param_1 + 0x12fc);
    local_resc = fVar17 - *(float *)(param_1 + 0x1300);
    uVar14 = FUN_14000ebec(&local_res8);
    FUN_14008c478();
    FUN_14008c478();
    if (*(short *)(param_1 + 0x20) == 0x11ee) {
      lVar7 = FUN_1401b4b9c();
      FUN_14019a410(lVar7 + 200,0x5e,fVar16,fVar17,uVar13,uVar14,0,0);
      DAT_14040a874 = DAT_14040a874 + 0x33;
    }
    else if (*(short *)(param_1 + 0x20) == 0x1874) {
      lVar7 = FUN_1401b4b9c();
      FUN_14019a410(lVar7 + 200,0xf2,fVar16,fVar17,uVar13,uVar14,0,0);
    }
  }
  if ((*(byte *)(param_1 + 0x1226) & 1) == 0) {
    if (*(short *)(param_1 + 0x1a) != 0x1cee) {
      if ((*(short *)(param_1 + 0x1a) + 0xdf10U & 0xfff9) == 0) {
        uVar9 = 0x7b;
        DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
      }
      goto LAB_1400b9ad4;
    }
    uVar6 = 0x61;
LAB_1400ba168:
    *(undefined1 *)(param_1 + 0x12d0) = 8;
LAB_1400ba7a3:
    uVar4 = *(ushort *)(param_1 + 0x1a);
    uVar9 = (ulonglong)uVar4;
    if ((((uVar4 != 0x17aa) && (uVar4 != 0x1cee)) &&
        ((uVar4 = uVar4 + 0xdf10, 6 < uVar4 ||
         (uVar9 = (ulonglong)uVar4, (0x55U >> (uVar4 & 0x1f) & 1) == 0)))) &&
       (uVar9 = FUN_14008bba4(param_1 + 0x12c4,0,*(float *)(param_1 + 0x1314) * 450.0),
       DAT_14040a878 < 104.032)) {
      uVar9 = (ulonglong)(uint)(int)DAT_14040a870;
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    if (uVar6 == 0x4e) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      *(undefined4 *)(param_1 + 0x1284) = 0x4e;
    }
LAB_1400b9c97:
    fVar16 = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x12d8);
LAB_1400babfc:
    *(float *)(param_1 + 0x12d8) = fVar16;
LAB_1400bac04:
    bVar12 = fVar16 == 0.25;
    bVar11 = fVar16 < 0.25;
  }
  else {
LAB_1400b9ad4:
    uVar6 = (uint)uVar9;
    if (uVar6 == 0x12) {
      uVar9 = FUN_1400c10f0(param_1);
      DAT_14040a874 = DAT_14040a874 + 1;
      return uVar9;
    }
    if ((uVar6 - 0x2f & 0xfffffffd) == 0) {
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
      uVar9 = FUN_1400bd8b4(param_1);
      DAT_14040a874 = DAT_14040a874 + 0x62;
      return uVar9;
    }
    if (((uVar6 == 1) || (uVar6 == 10)) || (uVar6 == 0x57)) {
      DAT_14040a874 = DAT_14040a874 + 0x36;
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      uVar9 = FUN_1400bacd0(param_1);
      return uVar9;
    }
    if (uVar6 == 0x4f) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      uVar9 = FUN_1400be628(param_1);
      return uVar9;
    }
    if (uVar6 == 0x60) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      uVar9 = FUN_1400be718(param_1);
      return uVar9;
    }
    if (((uVar6 - 0xd < 0x35) && ((0x10082020800201U >> ((ulonglong)(uVar6 - 0xd) & 0x3f) & 1) != 0)
        ) || ((uVar6 == 0x55 || (uVar6 == 0x66)))) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      uVar9 = FUN_1400bc490(param_1);
      return uVar9;
    }
    if (((uVar6 < 0x27) && ((0x4180a10840U >> (uVar9 & 0x3f) & 1) != 0)) ||
       ((uVar6 == 0x5c || (uVar6 == 0x54)))) {
      DAT_14040a878 = DAT_14040a878 + 4.0;
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      uVar9 = FUN_1400bb3f4(param_1);
      return uVar9;
    }
    if (uVar6 == 0x40) {
      *(undefined1 *)(param_1 + 0x12d0) = 0x11;
      uVar9 = FUN_1400be314(param_1);
      return uVar9;
    }
    if (uVar6 == 7) {
      uVar6 = FUN_140008a88(0);
      *(char *)(param_1 + 0x12d0) = (uVar6 % 200 < 100) + '\r';
      uVar9 = FUN_1400bbd6c(param_1);
      return uVar9;
    }
    if (((uVar6 < 0x1b) && ((0x6005000U >> (uVar6 & 0x1f) & 1) != 0)) ||
       ((uVar6 - 0x29 < 0x3b &&
        ((0x45400042c160801U >> ((ulonglong)(uVar6 - 0x29) & 0x3f) & 1) != 0)))) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      uVar9 = FUN_1400bc0b8(param_1);
      return uVar9;
    }
    if ((uVar6 - 0x78 & 0xfffffffb) == 0) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      FUN_14008bba4(param_1 + 0x12c4,0x43700000,*(float *)(param_1 + 0x1314) * 450.0);
      uVar9 = FUN_14008bba4(param_1 + 0x12c8,0,*(float *)(param_1 + 0x1314) * 450.0);
      if (DAT_14040a878 < 57.8086) {
        uVar9 = (ulonglong)(uint)(int)DAT_14040a870;
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
LAB_1400babec:
      fVar16 = *(float *)(param_1 + 0x12d8) + *(float *)(param_1 + 0x1314);
      goto LAB_1400babfc;
    }
    if (uVar6 == 0x7a) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      FUN_14008bba4(param_1 + 0x12c4,0,0x43b40000);
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
      uVar9 = FUN_14008bba4(param_1 + 0x12c8,0,0x43b40000);
      DAT_14040a874 = DAT_14040a874 + 1;
      goto LAB_1400b9c97;
    }
    if (((uVar6 - 0x13 < 0x3b) &&
        ((0x4c0000020004201U >> ((ulonglong)(uVar6 - 0x13) & 0x3f) & 1) != 0)) || (uVar6 == 0x7d)) {
      DAT_14040a874 = DAT_14040a874 + 1;
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      uVar9 = FUN_1400bc938(param_1);
      return uVar9;
    }
    if (uVar6 == 0x39) {
      *(undefined1 *)(param_1 + 0x12d0) = 8;
      uVar9 = FUN_1400bde64(param_1);
LAB_1400b9ce5:
      DAT_14040a878 = DAT_14040a878 + 6.0;
      return uVar9;
    }
    if (uVar6 == 0x27 || uVar6 == 0x28) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      uVar9 = FUN_1400baddc(param_1);
      return uVar9;
    }
    if ((uVar6 == 0x14) || (uVar6 == 0x62)) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      uVar9 = FUN_1400bd6b4(param_1);
      return uVar9;
    }
    if ((uVar6 - 2 & 0xffffffbf) == 0) {
      *(undefined1 *)(param_1 + 0x12d0) = 8;
      lVar7 = param_1 + 0x12c4;
      uVar13 = 0;
LAB_1400baaec:
      FUN_14008bba4(lVar7,uVar13,*(float *)(param_1 + 0x1314) * 450.0);
      *(float *)(param_1 + 0x12d8) = *(float *)(param_1 + 0x12d8) + *(float *)(param_1 + 0x1314);
      uVar9 = (ulonglong)(uint)(int)DAT_14040a878;
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
LAB_1400bab30:
      fVar16 = *(float *)(param_1 + 0x12d8);
      goto LAB_1400bac04;
    }
    if ((uVar6 == 4) || (uVar6 == 0x1b)) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      uVar9 = FUN_14008bba4(param_1 + 0x12c4,0,*(float *)(param_1 + 0x1314) * 450.0);
      *(float *)(param_1 + 0x12d8) = *(float *)(param_1 + 0x12d8) + *(float *)(param_1 + 0x1314);
      DAT_14040a874 = DAT_14040a874 + 1;
      goto LAB_1400bab30;
    }
    if (uVar6 == 0x2c) {
      DAT_14040a874 = DAT_14040a874 + 0x12;
      fVar16 = *(float *)(param_1 + 0x1314);
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      fVar17 = *(float *)(param_1 + 0x12c8) - fVar16 * 180.0;
      *(float *)(param_1 + 0x12c8) = fVar17;
      if (fVar17 < 0.0) {
        *(float *)(param_1 + 0x12c8) = fVar17 + 360.0;
      }
LAB_1400b9d90:
      lVar7 = param_1 + 0x12c4;
LAB_1400b9d97:
      fVar17 = 0.0;
LAB_1400b9d9b:
      fVar16 = fVar16 * 450.0;
LAB_1400b9da3:
      uVar9 = FUN_14008bba4(lVar7,fVar17,fVar16);
      goto LAB_1400babec;
    }
    if (((uVar6 < 0x36) && ((0x20482860008000U >> (uVar9 & 0x3f) & 1) != 0)) ||
       ((uVar6 - 0x3c < 0x3b &&
        ((0x4003a0444210801U >> ((ulonglong)(uVar6 - 0x3c) & 0x3f) & 1) != 0)))) {
      if ((*(short *)(param_1 + 0x1a) == 0x10b6) || ((uVar6 - 0x47 & 0xffffffdf) == 0)) {
        *(undefined1 *)(param_1 + 0x12d0) = 8;
      }
      else {
        *(undefined1 *)(param_1 + 0x12d0) = 4;
      }
      fVar16 = *(float *)(param_1 + 0x1314);
      fVar17 = fVar16 * 1500.0 + *(float *)(param_1 + 0x12c8);
      *(float *)(param_1 + 0x12c8) = fVar17;
      if (360.0 <= fVar17) {
        do {
          fVar17 = fVar17 + -360.0;
        } while (360.0 <= fVar17);
        *(float *)(param_1 + 0x12c8) = fVar17;
      }
      fVar17 = *(float *)(param_1 + 0x12c8);
      if (fVar17 < 0.0) {
        do {
          fVar17 = fVar17 + 360.0;
        } while (fVar17 < 0.0);
        *(float *)(param_1 + 0x12c8) = fVar17;
      }
      uVar9 = 0xc5a;
      if ((*(short *)(param_1 + 0x1a) == 0xc5a) ||
         (uVar9 = 0xe04, *(short *)(param_1 + 0x1a) == 0xe04)) {
        if (DAT_14040a878 < 120.302) {
          uVar9 = (ulonglong)(uint)(int)DAT_14040a870;
          DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
        }
        fVar16 = *(float *)(param_1 + 0x12c4) - *(float *)(param_1 + 0x1314) * 1500.0;
        *(float *)(param_1 + 0x12c4) = fVar16;
        if (fVar16 < 0.0) {
          do {
            fVar16 = fVar16 + 360.0;
          } while (fVar16 < 0.0);
          *(float *)(param_1 + 0x12c4) = fVar16;
        }
        if (DAT_14040a878 < 5.1905) {
          uVar9 = (ulonglong)(uint)(int)DAT_14040a870;
          DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
        }
        fVar16 = *(float *)(param_1 + 0x12c4);
        if (360.0 <= fVar16) {
          do {
            fVar16 = fVar16 + -360.0;
          } while (360.0 <= fVar16);
          *(float *)(param_1 + 0x12c4) = fVar16;
        }
        goto LAB_1400babec;
      }
      goto LAB_1400b9d90;
    }
    if (uVar6 == 0x36) {
      fVar16 = *(float *)(param_1 + 0x1314);
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      fVar17 = fVar16 * 1080.0 + *(float *)(param_1 + 0x12c4);
      *(float *)(param_1 + 0x12c4) = fVar17;
      if (360.0 <= fVar17) {
        do {
          fVar17 = fVar17 + -360.0;
        } while (360.0 <= fVar17);
        *(float *)(param_1 + 0x12c4) = fVar17;
      }
      fVar17 = *(float *)(param_1 + 0x12c4);
      if (fVar17 < 0.0) {
        do {
          fVar17 = fVar17 + 360.0;
        } while (fVar17 < 0.0);
        *(float *)(param_1 + 0x12c4) = fVar17;
      }
      lVar7 = param_1 + 0x12c8;
      goto LAB_1400b9d97;
    }
    if (uVar6 == 0x37) {
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      fVar17 = 260.0;
      FUN_14008bba4(param_1 + 0x12c4,0x43820000,*(float *)(param_1 + 0x1314) * 450.0);
      fVar16 = *(float *)(param_1 + 0x1314);
      lVar7 = param_1 + 0x12c8;
      goto LAB_1400b9d9b;
    }
    if (uVar6 != 0x52) {
      if (((uVar6 - 8 < 0x3e) && ((0x2000000000000201U >> ((ulonglong)(uVar6 - 8) & 0x3f) & 1) != 0)
          ) || (uVar6 == 0x72)) {
        *(undefined1 *)(param_1 + 0x12d0) = 4;
        uVar9 = FUN_14008bba4(param_1 + 0x12c4,0,*(float *)(param_1 + 0x1314) * 450.0);
        fVar16 = *(float *)(param_1 + 0x12d8) + *(float *)(param_1 + 0x1314);
        *(float *)(param_1 + 0x12d8) = fVar16;
        if (0.25 < fVar16) {
          *(undefined1 *)(param_1 + 0x1294) = 0;
        }
        if (((uVar6 == 0x11) && (*(float *)(param_1 + 0x129c) <= 0.0)) && (fVar16 < 0.2)) {
          if (*(char *)(param_1 + 0x1266) == '\0') {
            DAT_14040a878 = DAT_14040a878 + 5.0;
            FUN_1400ace38(param_1,&local_res8,1,0);
            fVar17 = local_resc;
            fVar16 = local_res8;
            local_c8 = *(float *)(param_1 + 0x12fc);
            local_c4 = *(float *)(param_1 + 0x1300);
            local_b8 = local_res8;
            local_b4 = local_resc;
            uVar13 = FUN_14008bb6c(&local_c8,&local_b8);
            local_res8 = fVar16 - *(float *)(param_1 + 0x12fc);
            local_resc = fVar17 - *(float *)(param_1 + 0x1300);
            uVar14 = FUN_14000ebec(&local_res8);
            fVar15 = (float)FUN_1402cfcd0();
            fVar16 = fVar16 + fVar15 * 8.0;
            fVar15 = (float)FUN_1402d0260();
            fVar17 = fVar17 + fVar15 * 8.0;
            if (*(short *)(param_1 + 0x1a) == 0x1d50) {
              local_res8 = *(float *)(param_1 + 0x12fc) - fVar16;
              local_resc = *(float *)(param_1 + 0x1300) - fVar17;
              pfVar10 = (float *)FUN_14000f390(&local_res8);
              DAT_14040a874 = DAT_14040a874 + 1;
              fVar16 = fVar16 + *pfVar10 * 12.0;
              DAT_14040a878 = DAT_14040a878 + 71528.9;
              fVar17 = fVar17 + pfVar10[1] * 12.0;
            }
            bVar3 = *(byte *)(param_1 + 0x1265);
            fVar15 = *(float *)(param_1 + 0x133c);
            lVar7 = FUN_1401b4b9c();
            uVar9 = FUN_14019a410(lVar7 + 200,0x47,
                                  (float)(int)((uint)bVar3 * -2 + 1) * fVar15 + fVar16,
                                  fVar17 + *(float *)(param_1 + 0x1340),uVar13,uVar14,0,0);
          }
          *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + 0.02;
        }
        *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) - *(float *)(param_1 + 0x1314);
        return uVar9;
      }
      if (((uVar6 < 0x34) && ((0x8200400000228U >> ((longlong)(int)uVar6 & 0x3fU) & 1) != 0)) ||
         ((uVar6 - 0x3e < 0x37 &&
          ((0x60c00008010403U >> ((longlong)(int)(uVar6 - 0x3e) & 0x3fU) & 1) != 0)))) {
LAB_1400ba115:
        if (uVar6 != 0x53) {
          if (uVar6 == 0x6c) {
            if (DAT_14040a878 < 136.147) {
              DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
            }
            *(undefined1 *)(param_1 + 0x12d0) = 0x16;
          }
          else if ((uVar6 == 0x3e || uVar6 == 0x3f) || (uVar6 == 0x75)) {
            *(undefined1 *)(param_1 + 0x12d0) = 0xf;
            DAT_14040a874 = DAT_14040a874 + 1;
          }
          else {
            if ((uVar6 - 0x59 < 0x15) && ((0x100101U >> (uVar6 - 0x59 & 0x1f) & 1) != 0))
            goto LAB_1400ba168;
            if (uVar6 == 0x7b) {
              *(undefined1 *)(param_1 + 0x12d0) = 0x11;
            }
            else {
              *(undefined1 *)(param_1 + 0x12d0) = 0xc;
            }
          }
          goto LAB_1400ba7a3;
        }
LAB_1400ba79c:
        *(undefined1 *)(param_1 + 0x12d0) = 0x1c;
        goto LAB_1400ba7a3;
      }
      if (uVar6 == 0x53) goto LAB_1400ba79c;
      if ((uVar6 - 0x61 < 0x1b) && ((0x4100609U >> (uVar6 - 0x61 & 0x1f) & 1) != 0))
      goto LAB_1400ba115;
      if (uVar6 == 0x50) {
        if (*(short *)(param_1 + 0x1a) == 0x1568) {
          *(undefined1 *)(param_1 + 0x12d0) = 4;
          uVar9 = FUN_1400be83c(param_1);
          DAT_14040a874 = DAT_14040a874 + 0x4a;
          return uVar9;
        }
LAB_1400ba4a9:
        *(undefined1 *)(param_1 + 0x12d0) = 4;
        local_res18 = (*(float *)(param_1 + 0x1230) + 7.0) -
                      (float)((uint)*(byte *)(param_1 + 0x1265) * 0xe);
        local_res1c = *(float *)(param_1 + 0x1234) - 14.0;
        local_c8 = *(float *)(param_1 + 0x12fc);
        local_c4 = *(float *)(param_1 + 0x1300);
        local_b8 = local_res18;
        local_b4 = local_res1c;
        fVar16 = (float)FUN_14008bb6c(&local_c8,&local_b8);
        fVar16 = fVar16 - 90.0;
        if (fVar16 < -180.0) {
          fVar16 = fVar16 + 360.0;
        }
        if ((uVar6 == 0x79) && (*(char *)(param_1 + 0x1265) != '\0')) {
          fVar16 = fVar16 * -1.0;
        }
        *(float *)(param_1 + 0x12c4) = fVar16;
        fVar16 = (float)FUN_14000ec0c((float *)(param_1 + 0x12fc),&local_res18);
        *(undefined4 *)(param_1 + 0x12b8) = 0;
        *(undefined4 *)(param_1 + 0x12c0) = 0;
        if (DAT_14040a878 < 148.105) {
          DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
        }
        FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                      *(float *)(param_1 + 0x1314) * 100.0);
        if (DAT_14040a878 < 154.834) {
          DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
        }
        FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                      *(float *)(param_1 + 0x1314) * 100.0);
        DAT_14040a874 = DAT_14040a874 + 1;
        *(float *)(param_1 + 0x12d8) = *(float *)(param_1 + 0x12d8) + *(float *)(param_1 + 0x1314);
        DAT_14040a874 = DAT_14040a874 + 1;
        FUN_14008bba4(param_1 + 0x12c8,0x41a00000,*(float *)(param_1 + 0x1314) * 900.0);
        DAT_14040a874 = DAT_14040a874 + 0x1a;
        if (*(char *)(param_1 + 0x12d1) == '\0') {
          fVar17 = *(float *)(param_1 + 0x12d8) / 0.2;
          fVar16 = (fVar16 / 48.0) * fVar17;
          fVar17 = fVar17 * 1.5;
          *(float *)(param_1 + 0x12a4) = fVar16;
          *(float *)(param_1 + 0x12a0) = fVar17;
          if (fVar17 < 0.01) {
            *(undefined4 *)(param_1 + 0x12a0) = 0x3c23d70a;
          }
          if (fVar16 < 0.01) {
            *(undefined4 *)(param_1 + 0x12a4) = 0x3c23d70a;
          }
          if (*(float *)(param_1 + 0x12d8) < 0.2) {
            return 0x3c23d70a;
          }
          DAT_14040a878 = DAT_14040a878 + 3.0;
          *(undefined1 *)(param_1 + 0x12d1) = 1;
          return 0x3c23d70a;
        }
        pfVar10 = (float *)(param_1 + 0x12a0);
        if (*pfVar10 <= 0.01 && *pfVar10 != 0.01) {
          *pfVar10 = 0.01;
        }
        pfVar1 = (float *)(param_1 + 0x12a4);
        if (*pfVar1 <= 0.01 && *pfVar1 != 0.01) {
          *pfVar1 = 0.01;
        }
        fVar16 = *pfVar1;
        fVar17 = *pfVar10;
        FUN_14008e514(pfVar10,0x3e99999a,
                      (1.0 / (fVar16 / fVar17)) * *(float *)(param_1 + 0x1314) * 100.0);
        FUN_14008e514(pfVar1,0x3e555555,*(float *)(param_1 + 0x1314) * 100.0 * (fVar16 / fVar17));
        uVar9 = FUN_14008bba4((float *)(param_1 + 0x12c4),0,*(float *)(param_1 + 0x1314) * 100.0);
        if (0.3 < *pfVar10) {
          return uVar9;
        }
        if (0.20833333 < *pfVar1) {
          return uVar9;
        }
        goto LAB_1400bac0d;
      }
      if (uVar6 == 0x6f) {
        if (*(short *)(param_1 + 0x1a) != 0) {
          uVar2 = *(undefined2 *)(param_1 + 0x1a);
LAB_1400ba1e6:
          uVar8 = FUN_1400a20d8();
          uVar8 = FUN_140278860(uVar8,uVar2);
          uVar9 = FUN_1400d2624(param_1,uVar8);
          return uVar9;
        }
        goto LAB_1400ba4a9;
      }
      if (uVar6 == 0x77) {
        if (*(short *)(param_1 + 0x10) != 0) {
          uVar2 = *(undefined2 *)(param_1 + 0x10);
          goto LAB_1400ba1e6;
        }
        goto LAB_1400ba4a9;
      }
      if (uVar6 == 0x7f) {
        if (*(short *)(param_1 + 0x1e) != 0) {
          iVar5 = FUN_1402d3d58();
          if (iVar5 % 100 == 6) {
            DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
          }
          uVar2 = *(undefined2 *)(param_1 + 0x1e);
          uVar8 = FUN_1400a20d8();
          uVar8 = FUN_140278860(uVar8,uVar2);
          DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
          FUN_1400d2624(param_1,uVar8);
          iVar5 = FUN_1402d3d58();
          if (iVar5 % 100 != 0x43) {
            return (longlong)iVar5 * 0x51eb851f & 0xffffffff;
          }
          DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
          return (ulonglong)(uint)(int)DAT_14040a870;
        }
        goto LAB_1400ba4a9;
      }
      if (uVar6 == 0x7e) {
        if (*(short *)(param_1 + 0x16) != 0) {
          uVar2 = *(undefined2 *)(param_1 + 0x16);
          uVar8 = FUN_1400a20d8();
          uVar8 = FUN_140278860(uVar8,uVar2);
          DAT_14040a878 = DAT_14040a878 + 210451.0;
          uVar9 = FUN_1400d2624(param_1,uVar8);
          goto LAB_1400b9ce5;
        }
        goto LAB_1400ba4a9;
      }
      if (uVar6 == 0x70) {
        if (*(short *)(param_1 + 0x18) != 0) {
          *(undefined1 *)(param_1 + 0x12d0) = 4;
          DAT_14040a878 = DAT_14040a878 + 185319.0;
          FUN_14008bba4(param_1 + 0x12c4,0xc2700000,*(float *)(param_1 + 0x1314) * 450.0);
          uVar13 = 0x42700000;
          lVar7 = param_1 + 0x12c8;
          goto LAB_1400baaec;
        }
        goto LAB_1400ba4a9;
      }
      if ((uVar6 != 0x71) || (*(short *)(param_1 + 0x16) == 0)) goto LAB_1400ba4a9;
      *(undefined1 *)(param_1 + 0x12d0) = 4;
      FUN_14008bba4(param_1 + 0x12c4,0,*(float *)(param_1 + 0x1314) * 450.0);
      DAT_14040a878 = DAT_14040a878 + 2.0;
      FUN_1400d5ecc(param_1,&local_res8,param_1 + 0x132c,0x40c00000,0x40800000);
      local_b8 = local_res8;
      local_c8 = *(float *)(param_1 + 0x12fc);
      local_b4 = local_resc;
      local_c4 = *(float *)(param_1 + 0x1300);
      fVar17 = (float)FUN_14008bb6c(&local_c8,&local_b8);
      fVar17 = fVar17 - 90.0;
      DAT_14040a874 = DAT_14040a874 + 2;
      if (fVar17 < 0.0) {
        fVar17 = fVar17 + 360.0;
      }
      if (*(char *)(param_1 + 0x1265) != '\0') {
        fVar17 = -fVar17;
      }
      lVar7 = param_1 + 0x12c8;
      fVar16 = *(float *)(param_1 + 0x1314) * 900.0;
      goto LAB_1400b9da3;
    }
    *(undefined1 *)(param_1 + 0x12d0) = 4;
    if (*(char *)(param_1 + 0x12d1) == '\0') {
      uVar13 = 0x43340000;
    }
    else {
      uVar13 = 0x43a50000;
    }
    DAT_14040a878 = DAT_14040a878 + 263917.0;
    FUN_14008bba4(param_1 + 0x12c4,uVar13,*(float *)(param_1 + 0x1314) * 860.0);
    uVar9 = FUN_14008bba4(param_1 + 0x12c8,uVar13,*(float *)(param_1 + 0x1314) * 860.0);
    DAT_14040a874 = DAT_14040a874 + 1;
    fVar16 = *(float *)(param_1 + 0x12d8) + *(float *)(param_1 + 0x1314);
    bVar12 = fVar16 == 0.55;
    bVar11 = fVar16 < 0.55;
    *(float *)(param_1 + 0x12d8) = fVar16;
  }
  if (bVar11 || bVar12) {
    return uVar9;
  }
LAB_1400bac0d:
  *(undefined1 *)(param_1 + 0x1294) = 0;
  return uVar9;
}
