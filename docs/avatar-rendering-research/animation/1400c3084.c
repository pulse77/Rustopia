
void FUN_1400c3084(longlong param_1)

{
  float fVar1;
  undefined4 uVar2;
  float fVar3;
  
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4();
  }
  else {
    fVar3 = *(float *)(param_1 + 0x1314);
    fVar1 = *(float *)(param_1 + 0x12d8);
    *(undefined1 *)(param_1 + 0x12d0) = 0xe;
    *(float *)(param_1 + 0x129c) = fVar3 + *(float *)(param_1 + 0x129c);
    if (*(char *)(param_1 + 0x12d1) == '\0') {
      if (1.0 <= fVar1) {
        *(undefined4 *)(param_1 + 0x12d8) = 0x3f800000;
      }
      else {
        *(float *)(param_1 + 0x12d8) = fVar3 * 3.0 + fVar1;
      }
      FUN_14008bba4(param_1 + 0x12c8,0x42200000,fVar3 * 200.0);
      fVar3 = *(float *)(param_1 + 0x1314) * 200.0;
      uVar2 = 0x43a00000;
    }
    else {
      if (fVar1 <= 0.0) {
        *(undefined4 *)(param_1 + 0x12d8) = 0;
      }
      else {
        *(float *)(param_1 + 0x12d8) = fVar1 - fVar3 * 3.0;
      }
      FUN_14008bba4(param_1 + 0x12c8,0,fVar3 * 150.0);
      uVar2 = 0;
      fVar3 = *(float *)(param_1 + 0x1314) * 150.0;
    }
    FUN_14008bba4(param_1 + 0x12c4,uVar2,fVar3);
    FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                  *(undefined4 *)(param_1 + 0x1314));
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                  *(undefined4 *)(param_1 + 0x1314));
    *(undefined4 *)(param_1 + 0x12ac) = 0;
    *(float *)(param_1 + 0x12b0) = *(float *)(param_1 + 0x12d8);
    if (1.0 < *(float *)(param_1 + 0x129c)) {
      *(undefined1 *)(param_1 + 0x12d1) = 1;
    }
    if ((2.0 <= *(float *)(param_1 + 0x129c)) ||
       ((*(float *)(param_1 + 0x12d8) == 0.0 && (*(char *)(param_1 + 0x12d1) == '\x01')))) {
      DAT_14040a878 = DAT_14040a878 + 3.0;
      *(undefined4 *)(param_1 + 0x129c) = 0;
      *(undefined1 *)(param_1 + 0x1294) = 0;
    }
  }
  return;
}


