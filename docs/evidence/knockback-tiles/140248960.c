void FUN_140248960(longlong param_1,float *param_2,longlong param_3)

{
  longlong lVar1;
  float fVar2;
  float fVar3;
  float local_res8;
  float local_resc;
  
  local_res8 = *(float *)(param_1 + 8) - *param_2;
  local_resc = *(float *)(param_1 + 0xc) - param_2[1];
  DAT_14040b7b0 = DAT_14040b7b0 + 0.0;
  FUN_14000f390(&local_res8);
  if (((*(short *)(param_1 + 0x33c) != 0x189c) || (param_1 == -0x3c8)) ||
     (*(char *)(param_1 + 0x165c) != '\b')) {
    lVar1 = FUN_1400a6e70();
    lVar1 = FUN_14029a560(*(undefined8 *)(lVar1 + 0x128));
    if (lVar1 != 0) {
      lVar1 = FUN_1400a6e70();
      lVar1 = FUN_14029a560(*(undefined8 *)(lVar1 + 0x128));
      if ((*(byte *)(lVar1 + 8) >> 6 & 1) != 0) goto LAB_140248b58;
    }
    fVar3 = 1.0;
    if (DAT_14040b7b0 < 190.319) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
    if (((*(short *)(param_1 + 0x346) == 0xc58) || (*(short *)(param_1 + 0x33e) == 0x1f0c)) ||
       (*(short *)(param_1 + 0x346) == 0x2132)) {
      fVar3 = 0.75;
    }
    fVar2 = (*(float *)(param_3 + 0x288) - *(float *)(param_3 + 0x294) * 0.5) * local_res8 * fVar3;
    if (fVar2 <= 12000.0) {
      if (fVar2 < -12000.0) {
        DAT_14040b7ac = DAT_14040b7ac + 1;
        fVar2 = -12000.0;
      }
    }
    else {
      fVar2 = 12000.0;
    }
    fVar3 = (*(float *)(param_3 + 0x288) - *(float *)(param_3 + 0x294) * 0.5) * local_resc * fVar3;
    if (fVar3 <= 12000.0) {
      if (fVar3 < -12000.0) {
        DAT_14040b7ac = DAT_14040b7ac + 1;
        fVar3 = -12000.0;
      }
    }
    else {
      fVar3 = 12000.0;
    }
    *(float *)(param_1 + 0x194) = *(float *)(param_1 + 0x198) + fVar2;
    *(float *)(param_1 + 0x18c) = *(float *)(param_1 + 0x198) * 0.5 + fVar2;
    DAT_14040b7ac = DAT_14040b7ac + 1;
    *(float *)(param_1 + 0x1a4) = *(float *)(param_1 + 0x1a8) + fVar3;
    *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + fVar3;
  }
LAB_140248b58:
  if (*(longlong *)(param_1 + 0x1c8) == 0) {
    *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x1800;
  }
  FUN_1400b72a4(param_1 + 0x3c8);
  return;
}
