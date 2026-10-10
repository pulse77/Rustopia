
void FUN_1400c329c(longlong param_1)

{
  float *pfVar1;
  float fVar2;
  
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4();
  }
  else {
    fVar2 = *(float *)(param_1 + 0x1314);
    *(undefined1 *)(param_1 + 0x12d0) = 0x11;
    *(float *)(param_1 + 0x129c) = fVar2 + *(float *)(param_1 + 0x129c);
    if (*(char *)(param_1 + 0x12d1) == '\0') {
      DAT_14040a874 = DAT_14040a874 + 0x62;
      if (1.0 <= *(float *)(param_1 + 0x12d8)) {
        *(undefined4 *)(param_1 + 0x12d8) = 0x3f800000;
      }
      else {
        *(float *)(param_1 + 0x12d8) =
             *(float *)(param_1 + 0x1314) * 3.0 + *(float *)(param_1 + 0x12d8);
      }
      pfVar1 = (float *)(param_1 + 0x12c8);
      if (*pfVar1 <= 275.0) {
        FUN_14008e514(pfVar1,0x43898000,*(float *)(param_1 + 0x1314) * 600.0);
      }
      else {
        fVar2 = *(float *)(param_1 + 0x1314) * 600.0 + *pfVar1;
        *pfVar1 = fVar2;
        if (360.0 <= fVar2) {
          *pfVar1 = fVar2 - 360.0;
        }
      }
      pfVar1 = (float *)(param_1 + 0x12c4);
      if (100.0 < *pfVar1 || *pfVar1 == 100.0) {
        FUN_14008e514(pfVar1,0x42c80000,*(float *)(param_1 + 0x1314) * 600.0);
      }
      else {
        DAT_14040a878 = DAT_14040a878 + 2.0;
        fVar2 = *pfVar1 - *(float *)(param_1 + 0x1314) * 600.0;
        *pfVar1 = fVar2;
        if (fVar2 < 0.0) {
          *pfVar1 = fVar2 + 360.0;
        }
      }
    }
    else {
      if (*(float *)(param_1 + 0x12d8) <= 0.0) {
        *(undefined4 *)(param_1 + 0x12d8) = 0;
      }
      else {
        *(float *)(param_1 + 0x12d8) = *(float *)(param_1 + 0x12d8) - fVar2 * 3.0;
      }
      FUN_14008bba4(param_1 + 0x12c8,0,fVar2 * 150.0);
      FUN_14008bba4(param_1 + 0x12c4,0,*(float *)(param_1 + 0x1314) * 150.0);
    }
    FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                  *(undefined4 *)(param_1 + 0x1314));
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                  *(undefined4 *)(param_1 + 0x1314));
    if (*(char *)(param_1 + 0x12d1) == '\0') {
      fVar2 = (float)FUN_1400904a4(1000);
      *(float *)(param_1 + 0x12ac) = fVar2 * 0.5;
    }
    else {
      *(undefined4 *)(param_1 + 0x12ac) = 0;
    }
    *(float *)(param_1 + 0x12b0) = *(float *)(param_1 + 0x12d8);
    if (9.0 < *(float *)(param_1 + 0x129c)) {
      *(undefined1 *)(param_1 + 0x12d1) = 1;
    }
    if ((10.0 <= *(float *)(param_1 + 0x129c)) ||
       ((*(float *)(param_1 + 0x12d8) == 0.0 && (*(char *)(param_1 + 0x12d1) == '\x01')))) {
      *(undefined4 *)(param_1 + 0x129c) = 0;
      DAT_14040a878 = DAT_14040a878 + 2.0;
      *(undefined1 *)(param_1 + 0x1294) = 0;
    }
  }
  return;
}


