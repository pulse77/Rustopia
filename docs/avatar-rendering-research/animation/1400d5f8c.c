
void FUN_1400d5f8c(longlong param_1,undefined8 param_2)

{
  float *pfVar1;
  float *pfVar2;
  char cVar3;
  int iVar4;
  undefined8 uVar5;
  undefined7 uVar6;
  bool bVar7;
  undefined4 uVar8;
  float fVar9;
  float fVar10;
  undefined4 uVar11;
  
  if ((10.0 < ABS(*(float *)(param_1 + 0x1238))) || (10.0 < ABS(*(float *)(param_1 + 0x123c)))) {
    FUN_1400c4fb4();
    return;
  }
  cVar3 = FUN_1400d6708();
  if (cVar3 == '\x01') {
    return;
  }
  bVar7 = (*(char *)(param_1 + 0x12d1) - 1U & 0xfd) == 0;
  uVar5 = CONCAT71((int7)((ulonglong)param_2 >> 8),1);
  *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x1314) + *(float *)(param_1 + 0x129c);
  *(byte *)(param_1 + 0x12d0) = (-bVar7 & 9U) + 8;
  FUN_1400d6644(param_1,uVar5,1);
  if (*(char *)(param_1 + 0x12d1) == '\x01') {
    uVar5 = 0;
  }
  else {
    if (*(char *)(param_1 + 0x12d1) != '\x03') goto LAB_1400d6079;
    uVar5 = CONCAT71((int7)((ulonglong)uVar5 >> 8),1);
  }
  FUN_1400aad10(param_1,uVar5,0);
LAB_1400d6079:
  if (bVar7) {
    fVar9 = 100.0;
    uVar11 = 0x43070000;
  }
  else {
    fVar9 = 0.0;
    uVar11 = 0;
  }
  pfVar1 = (float *)(param_1 + 0x12c4);
  fVar10 = *(float *)(param_1 + 0x1314) * 560.0;
  if ((90.0 < ABS(fVar9 - *pfVar1)) && (ABS(fVar9 - *pfVar1) < 180.0)) {
    fVar10 = *(float *)(param_1 + 0x1314) * 1000.0;
  }
  FUN_14008bba4(pfVar1,fVar9,fVar10);
  FUN_14008bba4(param_1 + 0x12c8,uVar11,fVar10);
  pfVar2 = (float *)(param_1 + 0x12b4);
  FUN_14008e514(pfVar2,*(undefined4 *)(param_1 + 0x12b8),*(float *)(param_1 + 0x1314) * 10.0);
  FUN_14008e514((float *)(param_1 + 0x12bc),*(undefined4 *)(param_1 + 0x12c0),
                *(float *)(param_1 + 0x1314) * 10.0);
  if (bVar7) {
    if (((fVar9 - 1.0 <= *pfVar1) && (*pfVar1 <= fVar9 + 1.0)) &&
       (iVar4 = FUN_14008c41c(8), iVar4 == 0)) {
      uVar11 = FUN_14008c478(0x41200000,0x42c80000);
      uVar8 = FUN_14008c478(0,0x43b40000);
      FUN_1400d64bc(param_1,*(float *)(param_1 + 0x1230) + 12.0,*(float *)(param_1 + 0x1234) - 6.0,
                    uVar8,uVar11);
    }
  }
  else if (*pfVar2 == *(float *)(param_1 + 0x12b8)) {
    uVar6 = (undefined7)((ulonglong)uVar5 >> 8);
    if (*(float *)(param_1 + 0x12b8) == -2.0) {
      if (*(short *)(param_1 + 0x1a) == 0xe0a) {
        FUN_1400d62f8(param_1,CONCAT71(uVar6,~*(byte *)(param_1 + 0x12d1)) & 0xffffffffffffff01);
      }
      *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
    }
    else {
      *(undefined4 *)(param_1 + 0x12b8) = 0xc0000000;
      if (*(short *)(param_1 + 0x1a) == 0xe0a) {
        FUN_1400d62f8(param_1,CONCAT71(uVar6,*(undefined1 *)(param_1 + 0x12d1)) & 0xffffffffffffff01
                     );
      }
    }
  }
  *(float *)(param_1 + 0x12bc) = *pfVar2;
  *(undefined4 *)(param_1 + 0x12c0) = *(undefined4 *)(param_1 + 0x12b8);
  if (1.0 <= *(float *)(param_1 + 0x129c)) {
    *(char *)(param_1 + 0x12d1) = *(char *)(param_1 + 0x12d1) + '\x01';
    *(float *)(param_1 + 0x129c) = *(float *)(param_1 + 0x129c) - 1.0;
    if (3 < *(byte *)(param_1 + 0x12d1)) {
      *(undefined1 *)(param_1 + 0x12d1) = 0;
    }
  }
  return;
}


