
void FUN_1400c285c(longlong param_1)

{
  longlong lVar1;
  float fVar2;
  undefined4 uVar3;
  float fVar4;
  float fVar5;
  
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4();
    DAT_14040a878 = DAT_14040a878 + 4.0;
  }
  else {
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) + *(float *)(param_1 + 0x1314);
    if (DAT_14040a878 < 172.78) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    *(char *)(param_1 + 0x12d0) = *(char *)(param_1 + 0x12d1) + '\x12';
    *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
    DAT_14040a874 = DAT_14040a874 + 1;
    *(undefined4 *)(param_1 + 0x12c0) = 0x3f800000;
    if (*(char *)(param_1 + 0x12d1) == '\0') {
      fVar5 = 135.0;
    }
    else {
      fVar5 = 225.0;
    }
    fVar4 = *(float *)(param_1 + 0x1314) * 420.0;
    FUN_14008bba4((float *)(param_1 + 0x12c4),fVar5,fVar4);
    FUN_14008bba4((float *)(param_1 + 0x12c8),360.0 - fVar5,fVar4);
    FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                  *(float *)(param_1 + 0x1314) * 20.0);
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                  *(float *)(param_1 + 0x1314) * 20.0);
    if ((*(float *)(param_1 + 0x12c4) == fVar5) && (*(float *)(param_1 + 0x12c8) == 360.0 - fVar5))
    {
      *(char *)(param_1 + 0x12d1) = '\x01' - *(char *)(param_1 + 0x12d1);
      DAT_14040a878 = DAT_14040a878 + 8.0;
      *(char *)(param_1 + 0x12d2) = *(char *)(param_1 + 0x12d2) + '\x01';
      if (*(char *)(param_1 + 0x1266) == '\0') {
        lVar1 = FUN_1401b4b9c();
        fVar4 = (float)FUN_14008c478(0xc2000000,0xc1800000);
        fVar5 = *(float *)(param_1 + 0x1234);
        fVar2 = (float)FUN_14008c478(0xc1000000,0x41000000);
        FUN_14019a410(lVar1 + 200,8,fVar2 + *(float *)(param_1 + 0x1230),fVar4 + fVar5,0,0,0,0);
      }
    }
    if (0.3 < *(float *)(param_1 + 0x129c)) {
      *(undefined4 *)(param_1 + 0x129c) = 0x3e99999a;
    }
    while (0.05 <= *(float *)(param_1 + 0x129c)) {
      *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) - 0.05;
      if (*(char *)(param_1 + 0x1266) == '\0') {
        lVar1 = FUN_1401b4b9c();
        uVar3 = FUN_14008c478(0,0x43b40000);
        fVar4 = (float)FUN_14008c478(0xc1c00000,0xc1000000);
        fVar5 = *(float *)(param_1 + 0x1234);
        fVar2 = (float)FUN_14008c478(0xc1000000,0x41000000);
        FUN_14019a410(lVar1 + 200,0x14,fVar2 + *(float *)(param_1 + 0x1230),fVar4 + fVar5,uVar3,0,0,
                      0);
      }
    }
    if (0x14 < *(byte *)(param_1 + 0x12d2)) {
      *(undefined1 *)(param_1 + 0x1294) = 0;
    }
  }
  return;
}


