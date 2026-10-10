
void FUN_1400c2bf0(longlong param_1)

{
  float fVar1;
  float fVar2;
  byte bVar3;
  char cVar4;
  longlong lVar5;
  float fVar6;
  
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4();
  }
  else {
    *(char *)(param_1 + 0x12d0) = *(char *)(param_1 + 0x12d1) + '\x12';
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x129c);
    FUN_14008bba4(param_1 + 0x12c4,0,*(float *)(param_1 + 0x1314) * 100.0);
    DAT_14040a874 = DAT_14040a874 + 1;
    FUN_14008bba4(param_1 + 0x12c8,0,*(float *)(param_1 + 0x1314) * 100.0);
    FUN_14008e514(param_1 + 0x12b4,*(undefined4 *)(param_1 + 0x12b8),
                  *(undefined4 *)(param_1 + 0x1314));
    FUN_14008e514(param_1 + 0x12bc,*(undefined4 *)(param_1 + 0x12c0),
                  *(undefined4 *)(param_1 + 0x1314));
    DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a878 + (int)DAT_14040a870);
    if (1.0 <= *(float *)(param_1 + 0x129c)) {
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a878 + (int)DAT_14040a870);
      cVar4 = '\x01' - *(char *)(param_1 + 0x12d1);
      *(char *)(param_1 + 0x12d1) = cVar4;
      *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) - 1.0;
      if (cVar4 == '\x01') {
        DAT_14040a874 = DAT_14040a874 + 0x60;
        bVar3 = *(byte *)(param_1 + 0x1265);
        fVar1 = *(float *)(param_1 + 0x1234);
        if (bVar3 == 0) {
          fVar6 = *(float *)(param_1 + 0x1230) + 8.0;
        }
        else {
          fVar6 = *(float *)(param_1 + 0x1230) + -8.0;
        }
        if (*(char *)(param_1 + 0x1266) == '\0') {
          fVar2 = *(float *)(param_1 + 0x133c);
          lVar5 = FUN_1401b4b9c();
          FUN_14019a410(lVar5 + 200,5,(float)(int)((uint)bVar3 * -2 + 1) * fVar2 + fVar6,
                        (fVar1 - 23.0) + *(float *)(param_1 + 0x1340),
                        (float)*(byte *)(param_1 + 0x1265),0,0,0);
        }
      }
    }
  }
  return;
}


