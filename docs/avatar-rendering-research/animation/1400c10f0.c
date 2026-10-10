
void FUN_1400c10f0(longlong param_1)

{
  float *pfVar1;
  float *pfVar2;
  short sVar3;
  int iVar4;
  undefined8 uVar5;
  longlong lVar6;
  undefined8 uVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  undefined4 uVar11;
  undefined4 uVar12;
  float fVar13;
  undefined4 local_c0;
  undefined4 local_bc;
  undefined1 local_b0 [16];
  undefined8 local_a0;
  undefined8 local_98;
  
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4();
    return;
  }
  sVar3 = *(short *)(param_1 + 0x1a);
  if ((((sVar3 == 0x622) || (sVar3 == 0x6ae)) || (sVar3 == 0x6b0)) || (sVar3 == 0x179c)) {
    FUN_1400c1a24(param_1);
LAB_1400c19d4:
    FUN_1400cfa30(param_1);
    return;
  }
  if (sVar3 == 0x6b2) {
    FUN_1400c1d14(param_1);
    goto LAB_1400c19d4;
  }
  if (sVar3 == 0x1224) {
    FUN_1400c1f1c(param_1);
    goto LAB_1400c19d4;
  }
  if (sVar3 == 0x1c4e) {
    FUN_1400c2338(param_1);
    goto LAB_1400c19d4;
  }
  if (sVar3 == 0x1f3c) {
    FUN_1400c2338(param_1);
    FUN_1400cfa30(param_1);
    if (*(char *)(param_1 + 0x125e) == '\0') {
      DAT_14040a874 = DAT_14040a874 + 0x4c;
      uVar5 = FUN_1401b4b9c();
      FUN_1402a9798(uVar5,*(undefined4 *)(param_1 + 0x1230),*(undefined4 *)(param_1 + 0x1234),0x1f3c
                   );
    }
    *(undefined4 *)(param_1 + 0x1358) = 0x15;
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    fVar8 = (float)FUN_14008c478(0xc0800000,0x40800000);
    fVar13 = *(float *)(param_1 + 0x1230);
    fVar10 = *(float *)(param_1 + 0x1234);
    fVar9 = (float)FUN_14008c478(0xc0800000);
    fVar10 = floorf(fVar10);
    iVar4 = FUN_14008c41c(6);
    if (iVar4 != 0) {
      return;
    }
    iVar4 = FUN_14008c41c(3);
    if (iVar4 == 0) {
      lVar6 = FUN_1401b4b9c();
      uVar5 = 0x16;
    }
    else {
      lVar6 = FUN_1401b4b9c();
      uVar5 = 0x17;
    }
    FUN_14019a410(lVar6 + 200,uVar5,fVar8 + (fVar13 - 20.0),fVar9 + (fVar10 - 40.0),0,0x3f800000,0,0
                 );
    return;
  }
  *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x129c);
  *(undefined1 *)(param_1 + 0x12d0) = 8;
  if (*(short *)(param_1 + 0x1a) == 0xce4) {
    if (*(char *)(param_1 + 0x125e) == '\0') {
      uVar5 = FUN_1401b4b9c();
      uVar7 = 0xce4;
LAB_1400c146f:
      FUN_1402a9798(uVar5,*(undefined4 *)(param_1 + 0x1230),*(undefined4 *)(param_1 + 0x1234),uVar7)
      ;
    }
LAB_1400c1487:
    *(undefined1 *)(param_1 + 0x12d0) = 0x11;
  }
  else {
    if (*(short *)(param_1 + 0x1c) != 0xdb8) {
      if (*(short *)(param_1 + 0x16) == 0x1a7c) {
        DAT_14040a878 = DAT_14040a878 + 4.0;
        if (*(char *)(param_1 + 0x125e) == '\0') {
          uVar5 = FUN_1401b4b9c();
          FUN_1402a9798(uVar5,*(undefined4 *)(param_1 + 0x1230),*(undefined4 *)(param_1 + 0x1234),
                        0x1a7c);
          if (DAT_14040a878 < 93.6768) {
            DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
          }
        }
      }
      else {
        if (*(short *)(param_1 + 0x1c) != 0x1df6) goto LAB_1400c148e;
        if (*(char *)(param_1 + 0x125e) == '\0') {
          DAT_14040a878 = DAT_14040a878 + 214516.0;
          uVar5 = FUN_1401b4b9c();
          uVar7 = 0x1df6;
          goto LAB_1400c146f;
        }
      }
      goto LAB_1400c1487;
    }
    if (*(char *)(param_1 + 0x125e) == '\0') {
      uVar5 = FUN_1401b4b9c();
      FUN_1402a9798(uVar5,*(undefined4 *)(param_1 + 0x1230),*(undefined4 *)(param_1 + 0x1234),0xdb8)
      ;
    }
  }
LAB_1400c148e:
  FUN_1400aad10(param_1,1 < *(byte *)(param_1 + 0x12d1),0);
  if ((*(byte *)(param_1 + 0x12d1) & 0xfd) == 0) {
    if (*(char *)(param_1 + 0x12d2) == '\0') {
      fVar13 = 135.0;
    }
    else {
      fVar13 = 225.0;
    }
  }
  else {
    DAT_14040a878 = DAT_14040a878 + 6.0;
    if (*(char *)(param_1 + 0x12d2) == '\x01') {
      fVar13 = 315.0;
    }
    else {
      fVar13 = 45.0;
    }
  }
  fVar10 = *(float *)(param_1 + 0x1314) * 560.0;
  pfVar1 = (float *)(param_1 + 0x12c4);
  if ((90.0 < ABS(fVar13 - *pfVar1)) && (ABS(fVar13 - *pfVar1) < 180.0)) {
    fVar10 = *(float *)(param_1 + 0x1314) * 1000.0;
  }
  FUN_14008bba4(pfVar1,fVar13,fVar10);
  FUN_14008bba4(param_1 + 0x12c8,360.0 - fVar13,fVar10);
  pfVar2 = (float *)(param_1 + 0x12b4);
  FUN_14008e514(pfVar2,*(undefined4 *)(param_1 + 0x12b8),*(float *)(param_1 + 0x1314) * 10.0);
  FUN_14008e514((float *)(param_1 + 0x12bc),*(undefined4 *)(param_1 + 0x12c0),
                *(float *)(param_1 + 0x1314) * 10.0);
  if ((*pfVar1 < fVar13 - 1.0) || (fVar13 + 1.0 < *pfVar1)) goto LAB_1400c17cc;
  *(char *)(param_1 + 0x12d2) = '\x01' - *(char *)(param_1 + 0x12d2);
  if (DAT_14040a878 < 113.597) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  if (*(short *)(param_1 + 0x1a) == 0xce4) {
    lVar6 = FUN_1401b4b9c();
    uVar11 = FUN_14008c478(0x41200000,0x42c80000);
    uVar12 = FUN_14008c478(0,0x43b40000);
    fVar10 = *(float *)(param_1 + 0x1234) - 6.0;
    fVar13 = *(float *)(param_1 + 0x1230) + 12.0;
  }
  else {
    if (*(short *)(param_1 + 0x16) == 0x1a7c) {
      lVar6 = FUN_1401b4b9c();
      uVar11 = FUN_14008c478(0x41200000,0x42c80000);
      uVar12 = FUN_14008c478(0,0x43b40000);
      FUN_14019a410(lVar6 + 200,0xa3,*(undefined4 *)(param_1 + 0x1230),
                    *(undefined4 *)(param_1 + 0x1234),uVar12,uVar11,0,0);
      if (DAT_14040a878 < 111.672) {
        DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
      }
      goto LAB_1400c17cc;
    }
    if (*(short *)(param_1 + 0x1c) != 0x1df6) goto LAB_1400c17cc;
    DAT_14040a878 = DAT_14040a878 + 235976.0;
    lVar6 = FUN_1401b4b9c();
    fVar13 = (float)FUN_14009045c(1000);
    uVar11 = FUN_14008c478(0x41200000,0x42c80000);
    uVar12 = FUN_14008c478(0,0x43b40000);
    fVar10 = (*(float *)(param_1 + 0x1234) - 32.0) + fVar13 * 4.0;
    fVar13 = *(float *)(param_1 + 0x1230);
  }
  FUN_14019a410(lVar6 + 200,0xa3,fVar13,fVar10,uVar12,uVar11,0,0);
LAB_1400c17cc:
  if (*pfVar2 == *(float *)(param_1 + 0x12b8)) {
    if (*(float *)(param_1 + 0x12b8) == -2.0) {
      DAT_14040a878 = DAT_14040a878 + 0.0;
      if (*(short *)(param_1 + 0x1a) == 0xe0a) {
        if ((*(byte *)(param_1 + 0x12d1) & 1) == 0) {
          local_98 = 0xf;
          local_a0 = 0;
          local_b0[0] = 0;
          FUN_140004e60(local_b0,"audio/clatter2.wav",0x12);
        }
        else {
          uVar5 = FUN_1400a20d8();
          lVar6 = FUN_140278860(uVar5,0xe0a);
          local_98 = 0xf;
          local_a0 = 0;
          local_b0[0] = 0;
          FUN_140004d38(local_b0,lVar6 + 0xe8,0,0xffffffffffffffff);
        }
        local_c0 = *(undefined4 *)(param_1 + 0x1230);
        local_bc = *(undefined4 *)(param_1 + 0x1234);
        uVar5 = FUN_1400a6e70();
        FUN_1401a8bf8(uVar5,&local_c0,local_b0);
      }
      *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
    }
    else {
      *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
      if (*(short *)(param_1 + 0x1a) == 0xe0a) {
        if ((*(byte *)(param_1 + 0x12d1) & 1) == 0) {
          uVar5 = FUN_1400a20d8();
          lVar6 = FUN_140278860(uVar5,0xe0a);
          local_98 = 0xf;
          local_a0 = 0;
          local_b0[0] = 0;
          FUN_140004d38(local_b0,lVar6 + 0xe8,0,0xffffffffffffffff);
        }
        else {
          local_98 = 0xf;
          local_a0 = 0;
          local_b0[0] = 0;
          FUN_140004e60(local_b0,"audio/clatter2.wav",0x12);
        }
        local_c0 = *(undefined4 *)(param_1 + 0x1230);
        local_bc = *(undefined4 *)(param_1 + 0x1234);
        uVar5 = FUN_1400a6e70();
        FUN_1401a8bf8(uVar5,&local_c0,local_b0);
      }
    }
  }
  *(float *)(param_1 + 0x12bc) = *pfVar2;
  *(undefined4 *)(param_1 + 0x12c0) = *(undefined4 *)(param_1 + 0x12b8);
  if (*(float *)(param_1 + 0x129c) < 1.0) {
    return;
  }
  *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) - 1.0;
  *(char *)(param_1 + 0x12d1) = *(char *)(param_1 + 0x12d1) + '\x01';
  if (*(byte *)(param_1 + 0x12d1) < 4) {
    return;
  }
  *(undefined1 *)(param_1 + 0x12d1) = 0;
  return;
}


