void FUN_1400aa864(longlong param_1,undefined8 param_2)
{
  undefined1 uVar1;
  undefined4 uVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  float fVar6;
  FUN_1400b7ab4();
  uVar2 = FUN_14025ca5c(param_2);
  *(undefined4 *)(param_1 + 0x1210) = uVar2;
  iVar3 = FUN_14008c41c(2);
  FUN_1400aad10(param_1,iVar3 != 0,0);
  iVar3 = FUN_1402d3d58();
  if (iVar3 % 100 == 10) {
    DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
  }
  iVar3 = FUN_14008c41c(9);
  *(undefined1 *)(param_1 + 0x1294) = 0;
  if (iVar3 == 5) {
    iVar3 = 0;
  }
  if (iVar3 == 6) {
    iVar3 = 0;
  }
  if (iVar3 == 7) {
    iVar3 = 0;
  }
  uVar1 = (char)iVar3;
  if (iVar3 == 3) {
    uVar1 = 0;
  }
  *(undefined1 *)(param_1 + 0x12d0) = uVar1;
  iVar3 = FUN_14008c41c(0x10);
  if (iVar3 == 2) {
    iVar3 = 0;
  }
  if ((((iVar3 != 0xe) || (iVar4 = FUN_14008c41c(100), iVar5 = iVar3, iVar3 = 0, 10 < iVar4)) &&
      ((iVar3 != 0xf || (iVar4 = FUN_14008c41c(100), iVar5 = iVar3, iVar3 = 0, 10 < iVar4)))) &&
     ((((iVar3 != 9 || (iVar4 = FUN_14008c41c(100), iVar5 = iVar3, iVar3 = 0, 1 < iVar4)) &&
       ((iVar3 != 4 || (iVar4 = FUN_14008c41c(100), iVar5 = iVar3, iVar3 = 0, 10 < iVar4)))) &&
      (((iVar3 != 3 || (iVar4 = FUN_14008c41c(100), iVar5 = iVar3, iVar3 = 0, 10 < iVar4)) &&
       ((iVar3 == 0xb || ((iVar5 = iVar3, iVar3 == 0xc && (iVar3 = FUN_14008c41c(100), 10 < iVar3)))
        ))))))) {
    iVar5 = 0;
  }
  *(int *)(param_1 + 0x1358) = iVar5;
  iVar3 = FUN_14008c41c(3);
  if (iVar3 == 0) {
    uVar2 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x12c4) = uVar2;
    *(undefined4 *)(param_1 + 0x12c8) = uVar2;
  }
  else if (iVar3 == 1) {
    fVar6 = (float)FUN_14008c478();
    *(float *)(param_1 + 0x12c4) = fVar6;
    *(float *)(param_1 + 0x12c8) = 360.0 - fVar6;
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  }
  else if (iVar3 == 2) {
    *(undefined8 *)(param_1 + 0x12c4) = 0;
    DAT_14040a874 = DAT_14040a874 + 1;
  }
  iVar3 = FUN_14008c41c(0x96);
  if (iVar3 == 0) {
    FUN_1400b82a4(param_1);
  }
  iVar3 = FUN_14008c41c(100);
  if (iVar3 == 0) {
    *(undefined1 *)(param_1 + 0x1294) = 0xc;
    *(undefined1 *)(param_1 + 0x12d1) = 0;
    *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x12c0) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x129c) = 0;
  }
  iVar3 = FUN_14008c41c(100);
  if (iVar3 == 0) {
    FUN_1400b8174(param_1);
  }
  iVar3 = FUN_14008c41c(100);
  if (iVar3 == 0) {
    DAT_14040a878 = DAT_14040a878 + 8.0;
    *(undefined1 *)(param_1 + 0x1294) = 0x19;
    *(undefined1 *)(param_1 + 0x12d1) = 0;
    *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x12c0) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x129c) = 0;
  }
  iVar3 = FUN_14008c41c(100);
  if (iVar3 == 0) {
    FUN_1400b5394(param_1);
  }
  iVar3 = FUN_14008c41c(100);
  if (iVar3 == 0) {
    *(undefined1 *)(param_1 + 0x1294) = 0xb;
    *(undefined1 *)(param_1 + 0x12d1) = 0;
    *(undefined4 *)(param_1 + 0x12b8) = 0;
    *(undefined4 *)(param_1 + 0x12c0) = 0;
    DAT_14040a874 = DAT_14040a874 + 0xe;
    *(undefined4 *)(param_1 + 0x129c) = 0;
    iVar3 = FUN_1402d3d58();
    if (iVar3 % 100 == 0x32) {
      DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
    }
    *(undefined1 *)(param_1 + 0x12d0) = 0x11;
    *(undefined8 *)(param_1 + 0x12c4) = 0x43910000;
  }
  iVar3 = FUN_14008c41c(100);
  if (iVar3 == 0) {
    *(undefined1 *)(param_1 + 0x1294) = 10;
    *(undefined1 *)(param_1 + 0x12d1) = 0;
    *(undefined4 *)(param_1 + 0x12b8) = 0;
    *(undefined4 *)(param_1 + 0x12c0) = 0;
    DAT_14040a874 = DAT_14040a874 + 8;
    *(undefined4 *)(param_1 + 0x129c) = 0;
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
    *(undefined1 *)(param_1 + 0x12d0) = 8;
    *(undefined8 *)(param_1 + 0x12c4) = 0x43870000;
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  }
  iVar3 = FUN_14008c41c(100);
  if (iVar3 == 0) {
    DAT_14040a878 = DAT_14040a878 + 272104.0;
    *(undefined1 *)(param_1 + 0x1294) = 7;
    DAT_14040a878 = DAT_14040a878 + 178378.0;
    *(undefined1 *)(param_1 + 0x12d1) = 0;
    *(undefined4 *)(param_1 + 0x12b8) = 0;
    *(undefined4 *)(param_1 + 0x12c0) = 0;
    *(undefined4 *)(param_1 + 0x129c) = 0;
    if (DAT_14040a878 < 184.55) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    *(undefined4 *)(param_1 + 0x12c4) = 0;
    uVar2 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x12c8) = uVar2;
    iVar3 = FUN_1402d3d58();
    if (iVar3 % 100 == 0x14) {
      DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
    }
  }
  if (*(short *)(param_1 + 0x10) == 0x4c0) {
    *(uint *)(param_1 + 0x1224) = *(uint *)(param_1 + 0x1224) | 0x10;
  }
  return;
}
