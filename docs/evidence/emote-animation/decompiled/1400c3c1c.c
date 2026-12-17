void FUN_1400c3c1c(longlong param_1)
{
  float fVar1;
  *(undefined4 *)(param_1 + 0x12b8) = 0;
  *(undefined4 *)(param_1 + 0x12c0) = 0;
  DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
  FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                *(float *)(param_1 + 0x1314) * 30.0);
  FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                *(float *)(param_1 + 0x1314) * 30.0);
  DAT_14040a874 = DAT_14040a874 + 1;
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    *(undefined1 *)(param_1 + 0x1294) = 0;
    DAT_14040a878 = DAT_14040a878 + 0.0;
    return;
  }
  *(char *)(param_1 + 0x12d0) = (*(short *)(param_1 + 0x16) == 0x1bae) + '\x03';
  if ((*(float *)(param_1 + 0x12c4) < 245.0) || (246.0 < *(float *)(param_1 + 0x12c4))) {
    DAT_14040a874 = DAT_14040a874 + 0x3a;
    fVar1 = *(float *)(param_1 + 0x12c4);
    if ((245.0 <= fVar1) || (*(float *)(param_1 + 0x1314) * 2000.0 + fVar1 <= 245.0)) {
      *(float *)(param_1 + 0x12c4) = *(float *)(param_1 + 0x1314) * 2000.0 + fVar1;
    }
    else {
      *(undefined4 *)(param_1 + 0x12c4) = 0x43750000;
    }
    fVar1 = *(float *)(param_1 + 0x12c4);
    if (360.0 <= fVar1) {
      do {
        fVar1 = fVar1 + -360.0;
      } while (360.0 <= fVar1);
      *(float *)(param_1 + 0x12c4) = fVar1;
    }
  }
  fVar1 = *(float *)(param_1 + 0x12c8);
  if (fVar1 < 245.0) {
LAB_1400c3dab:
    if (*(float *)(param_1 + 0x1314) * 2000.0 + fVar1 <= 245.0) goto LAB_1400c3dc8;
    *(undefined4 *)(param_1 + 0x12c8) = 0x43750000;
  }
  else {
    if (fVar1 <= 246.0) goto LAB_1400c3e02;
    if (fVar1 < 245.0) goto LAB_1400c3dab;
LAB_1400c3dc8:
    *(float *)(param_1 + 0x12c8) = *(float *)(param_1 + 0x1314) * 2000.0 + fVar1;
  }
  fVar1 = *(float *)(param_1 + 0x12c8);
  if (360.0 <= fVar1) {
    do {
      fVar1 = fVar1 + -360.0;
    } while (360.0 <= fVar1);
    *(float *)(param_1 + 0x12c8) = fVar1;
  }
LAB_1400c3e02:
  *(undefined4 *)(param_1 + 0x1328) = 0x3dcccccd;
  if (*(float *)(param_1 + 0x123c) != 0.0) {
    *(undefined1 *)(param_1 + 0x1294) = 2;
  }
  return;
}
