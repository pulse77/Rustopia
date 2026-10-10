
void FUN_1400c2628(longlong param_1)

{
  float *pfVar1;
  undefined4 uVar2;
  float fVar3;
  undefined4 uVar4;
  
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4();
  }
  else {
    *(undefined1 *)(param_1 + 0x12d0) = 0xf;
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
    if (*(char *)(param_1 + 0x12d1) == '\0') {
      uVar4 = 0x43340000;
      uVar2 = 0x40800000;
    }
    else {
      uVar2 = 0xbf800000;
      DAT_14040a878 = DAT_14040a878 + 54012.6;
      uVar4 = 0x43a50000;
    }
    fVar3 = *(float *)(param_1 + 0x1314) * 860.0;
    *(undefined4 *)(param_1 + 0x12c0) = uVar2;
    *(undefined4 *)(param_1 + 0x12b8) = uVar2;
    FUN_14008bba4((float *)(param_1 + 0x12c4),uVar4,fVar3);
    pfVar1 = (float *)(param_1 + 0x12c8);
    FUN_14008bba4(pfVar1,uVar4,fVar3);
    DAT_14040a878 = DAT_14040a878 + 3.0;
    FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                  *(float *)(param_1 + 0x1314) * 20.0);
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                  *(float *)(param_1 + 0x1314) * 20.0);
    fVar3 = *(float *)(param_1 + 0x12c4);
    if (((fVar3 == 180.0) && (*pfVar1 == 180.0)) && (*(char *)(param_1 + 0x12d1) == '\0')) {
      *(undefined1 *)(param_1 + 0x12d1) = 1;
    }
    else if (((fVar3 == 330.0) && (*pfVar1 == 330.0)) && (*(char *)(param_1 + 0x12d1) == '\x01')) {
      *(undefined1 *)(param_1 + 0x12d1) = 0;
    }
    if (((3.0 <= *(float *)(param_1 + 0x129c)) && (*(char *)(param_1 + 0x12d1) == '\x01')) &&
       ((300.0 < fVar3 && (300.0 < *pfVar1)))) {
      *(undefined1 *)(param_1 + 0x1294) = 0;
    }
    if (4.0 <= *(float *)(param_1 + 0x129c)) {
      *(undefined1 *)(param_1 + 0x1294) = 0;
    }
  }
  return;
}


