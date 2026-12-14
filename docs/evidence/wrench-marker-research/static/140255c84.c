
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

float * FUN_140255c84(longlong param_1,float *param_2)

{
  float fVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  
  _DAT_14040b938 = _DAT_14040b938 + 1;
  fVar1 = *(float *)(param_1 + 8);
  fVar2 = *(float *)(param_1 + 0xc);
  *param_2 = fVar1;
  fVar3 = *(float *)(param_1 + 0x10);
  param_2[1] = fVar2;
  fVar4 = *(float *)(param_1 + 0x14);
  param_2[2] = fVar1 + fVar3;
  param_2[3] = fVar2 + fVar4;
  return param_2;
}


