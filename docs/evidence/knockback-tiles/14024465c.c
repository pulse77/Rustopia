void FUN_14024465c(longlong param_1,float *param_2,float *param_3,char param_4)

{
  float fVar1;
  float fVar2;
  float fVar3;
  
  if (*(float *)(param_1 + 0x250) - *(float *)(param_1 + 0x25c) * 0.5 <= 0.0) {
    fVar1 = (DAT_14040b848 - DAT_14040b854 * 0.5) * -0.0625;
  }
  else {
    if (*param_3 < 0.0) {
      *param_3 = *param_3 * -1.0;
      goto LAB_140244704;
    }
    DAT_14040b7ac = DAT_14040b7ac + 0x23;
    fVar1 = -(DAT_14040b848 - DAT_14040b854 * 0.5);
  }
  *param_3 = fVar1;
LAB_140244704:
  *(undefined1 *)(param_1 + 0x184) = 0;
  if (param_4 == '\0') {
    FUN_140244e70();
  }
  else {
    FUN_140244e04();
  }
  if (*param_2 == 0.0) {
    if (*(char *)(param_1 + 0x131) == '\0') {
      *param_2 = 1.0;
    }
    else {
      *param_2 = -1.0;
      DAT_14040b7ac = DAT_14040b7ac + 10;
    }
  }
  fVar1 = *param_2;
  fVar2 = DAT_14040b838 - DAT_14040b844 * 0.5;
  if (fVar1 < 0.0) {
    fVar3 = -fVar2;
    if (fVar1 <= -fVar2) {
      fVar3 = fVar1;
    }
  }
  else {
    fVar3 = fVar2;
    if (fVar2 <= fVar1) {
      fVar3 = fVar1;
    }
  }
  *param_2 = fVar3;
  *(undefined1 *)(param_1 + 0x1d9) = 1;
  DAT_14040b7b0 = DAT_14040b7b0 + 10915.1;
  if (*(float *)(param_1 + 0x1c18) - *(float *)(param_1 + 0x1c24) * 0.5 != 0.0) {
    FUN_140247794(param_1);
  }
  return;
}
