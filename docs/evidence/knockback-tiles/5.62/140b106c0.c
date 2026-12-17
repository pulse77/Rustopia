void FUN_140b106c0(longlong param_1)

{
  float fVar1;
  float fVar2;
  
  fVar1 = *(float *)(param_1 + 0x372c);
  *(float *)(param_1 + 0x3718) = *(float *)(param_1 + 0x371c) + 0.0;
  fVar2 = *(float *)(param_1 + 0x374c);
  *(float *)(&DAT_00003710 + param_1) = *(float *)(param_1 + 0x371c) * 0.5 + 0.0;
  *(float *)(param_1 + 0x3748) = fVar2 + 0.0;
  *(float *)(param_1 + 0x3740) = fVar2 * 0.5 + 0.0;
  *(float *)(param_1 + 0x3728) = fVar1 + 0.0;
  *(float *)(param_1 + 0x3720) = fVar1 * 0.5 + 0.0;
  *(float *)(param_1 + 0x3738) = *(float *)(param_1 + 0x373c) + 0.0;
  *(float *)(param_1 + 0x3730) = *(float *)(param_1 + 0x373c) * 0.5 + 0.0;
  return;
}
