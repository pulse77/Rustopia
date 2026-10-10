
void FUN_1400bf0d4(longlong param_1)

{
  float *pfVar1;
  short sVar2;
  char cVar3;
  int iVar4;
  undefined4 uVar5;
  int iVar6;
  int iVar7;
  undefined8 uVar8;
  longlong lVar9;
  float fVar10;
  float fVar11;
  
  if (*(char *)(param_1 + 0x1294) == '\x0e') {
    *(undefined1 *)(param_1 + 0x1294) = 0;
  }
  if (*(char *)(param_1 + 0x125f) == '\0') {
    iVar4 = FUN_1402d3d58();
    if (iVar4 % 100 == 0x5a) {
      DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
    }
    *(undefined1 *)(param_1 + 0x1294) = 2;
    FUN_1400bf68c(param_1);
    return;
  }
  if (((((*(float *)(param_1 + 0x1238) != 0.0) && (*(short *)(param_1 + 0x1a) != 0x754)) &&
       (*(short *)(param_1 + 0x16) != 0xc02)) &&
      ((*(short *)(param_1 + 0x14) != 0x1352 && (*(short *)(param_1 + 0x16) != 0x18e4)))) &&
     ((*(short *)(param_1 + 0x20) != 0x17b0 &&
      ((*(short *)(param_1 + 0x1c) != 0x218a || ((*(byte *)(param_1 + 0x1226) & 1) != 0)))))) {
    FUN_1400c4fb4();
    FUN_1400bfff0(param_1);
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    return;
  }
  FUN_14008e514((float *)(param_1 + 0x12b4),*(undefined4 *)(param_1 + 0x12b8),
                *(float *)(param_1 + 0x1314) * 20.0);
  FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                *(float *)(param_1 + 0x1314) * 20.0);
  *(undefined4 *)(param_1 + 0x12b8) = 0;
  *(undefined1 *)(param_1 + 0x12d0) = 0;
  DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  *(undefined4 *)(param_1 + 0x12c0) = 0;
  if ((*(byte *)(param_1 + 0x1226) & 1) != 0) {
    FUN_1400c5040(param_1);
    return;
  }
  if ((*(short *)(param_1 + 0x16) == 0x20a4) && (*(char *)(param_1 + 0x125f) != '\0')) {
    uVar8 = FUN_1400a2050();
    uVar5 = FUN_1400077e8(uVar8);
    iVar6 = FUN_140008a88(uVar5);
    iVar4 = *(int *)(param_1 + 0x1280);
    iVar7 = FUN_1402d3d58();
    if (iVar7 % 5000 + 1000U < (uint)(iVar6 - iVar4)) {
      uVar8 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar8);
      uVar5 = FUN_140008a88(uVar5);
      *(undefined4 *)(param_1 + 0x1280) = uVar5;
      lVar9 = FUN_1401b4b9c();
      FUN_14019a410(lVar9 + 200,0x129,
                    *(float *)(param_1 + 0x1250) + *(float *)(param_1 + 0x1230) +
                    (float)(int)((-(uint)(*(char *)(param_1 + 0x1265) != '\0') & 4) - 2),
                    (*(float *)(param_1 + 0x1254) + *(float *)(param_1 + 0x1234)) - 10.0,0,0,0,0);
      DAT_14040a874 = DAT_14040a874 + 3;
    }
  }
  if (*(short *)(param_1 + 0x1a) == 0xb4a) {
    FUN_14008bba4(param_1 + 0x12c4,0x43a78000,*(float *)(param_1 + 0x1314) * 600.0);
    uVar8 = 400;
  }
  else {
    if (*(short *)(param_1 + 0x1a) != 0x10b6) {
      cVar3 = FUN_14027bdac(*(undefined2 *)(param_1 + 0x16));
      if (cVar3 == '\0') {
        if (*(short *)(param_1 + 0x16) == 0x18e8) {
          DAT_14040a874 = DAT_14040a874 + 1;
          FUN_14008bba4(param_1 + 0x12c4,0x43af0000,*(float *)(param_1 + 0x1314) * 900.0);
          DAT_14040a874 = DAT_14040a874 + 1;
          FUN_14008bba4(param_1 + 0x12c8,0x439b0000,*(float *)(param_1 + 0x1314) * 900.0);
          DAT_14040a874 = DAT_14040a874 + 1;
          return;
        }
        sVar2 = *(short *)(param_1 + 0x1a);
        if (sVar2 == 0x1046) {
          fVar10 = *(float *)(param_1 + 0x12c4);
          if ((20.0 < fVar10) || (fVar10 < -20.0)) {
            fVar10 = *(float *)(param_1 + 0x1314) * 900.0;
          }
          else {
            fVar10 = *(float *)(param_1 + 0x1314) * 100.0;
          }
          FUN_14008bba4((float *)(param_1 + 0x12c4),0,fVar10);
          if ((310.0 < *(float *)(param_1 + 0x12c8)) || (*(float *)(param_1 + 0x12c8) < 270.0)) {
            fVar11 = *(float *)(param_1 + 0x1314) * 900.0;
          }
          else {
            fVar11 = *(float *)(param_1 + 0x1314) * 100.0;
          }
          fVar10 = 290.0;
        }
        else {
          if ((sVar2 == 0x1cee) ||
             (((ushort)(sVar2 + 0xdf10U) < 7 &&
              ((0x55U >> ((ushort)(sVar2 + 0xdf10U) & 0x1f) & 1) != 0)))) {
            FUN_1400d1dcc(param_1);
            return;
          }
          pfVar1 = (float *)(param_1 + 0x12c4);
          if (sVar2 == 0x1f3c) {
            fVar11 = *(float *)(param_1 + 0x1314) * 900.0;
            FUN_14008bba4(pfVar1,0,fVar11);
            fVar10 = -30.0;
          }
          else {
            if ((((20.0 < *pfVar1) || (*pfVar1 < -20.0)) || (20.0 < *(float *)(param_1 + 0x12c8)))
               || (*(float *)(param_1 + 0x12c8) < -20.0)) {
              fVar11 = *(float *)(param_1 + 0x1314) * 900.0;
            }
            else {
              fVar11 = *(float *)(param_1 + 0x1314) * 100.0;
            }
            FUN_14008bba4(pfVar1,0,fVar11);
            fVar10 = 0.0;
          }
        }
      }
      else {
        DAT_14040a874 = DAT_14040a874 + 0x3f;
        fVar10 = (*(float *)(param_1 + 0x12b4) + 1.0) * 10.0 - 45.0;
        FUN_14008bba4(param_1 + 0x12c4,fVar10,*(float *)(param_1 + 0x1314) * 900.0);
        fVar11 = *(float *)(param_1 + 0x1314) * 900.0;
      }
      goto LAB_1400bf5fb;
    }
    FUN_14008bba4(param_1 + 0x12c4,0x43a78000,*(float *)(param_1 + 0x1314) * 600.0);
    DAT_14040a874 = DAT_14040a874 + 0x41;
    uVar8 = 800;
  }
  fVar11 = *(float *)(param_1 + 0x1314) * 900.0;
  fVar10 = (float)FUN_14009045c(uVar8);
  fVar10 = fVar10 * 10.0 + 270.0;
LAB_1400bf5fb:
  FUN_14008bba4(param_1 + 0x12c8,fVar10,fVar11);
  return;
}

