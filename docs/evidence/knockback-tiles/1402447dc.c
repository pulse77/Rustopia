void FUN_1402447dc(longlong param_1,float *param_2,undefined8 param_3,char param_4)

{
  float fVar1;
  float fVar2;
  float fVar3;
  
  if (param_4 == '\0') {
    FUN_140244e70();
  }
  else {
    FUN_140244e04();
  }
  fVar3 = -*param_2;
  *param_2 = fVar3;
  if (*(char *)(param_1 + 0x1d9) == '\0') {
    fVar1 = DAT_14040b838 - DAT_14040b844 * 0.5;
    if (fVar3 < 0.0) {
      fVar2 = -fVar1;
      if (fVar3 <= -fVar1) {
        fVar2 = fVar3;
      }
    }
    else {
      fVar2 = fVar1;
      if (fVar1 <= fVar3) {
        fVar2 = fVar3;
      }
    }
    *param_2 = fVar2;
  }
  if (*(float *)(param_1 + 0x1c18) - *(float *)(param_1 + 0x1c24) * 0.5 != 0.0) {
    FUN_140247794(param_1);
    DAT_14040b7b0 = DAT_14040b7b0 + 8.0;
  }
  return;
}
