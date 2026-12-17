void FUN_1400904a4(uint param_1)
{
  undefined8 uVar1;
  ulonglong uVar2;
  float fVar3;
  uVar1 = FUN_1400a2050();
  uVar2 = FUN_1400077d8(uVar1);
  fVar3 = ((float)(int)((uVar2 & 0xffffffff) % (ulonglong)param_1) / (float)(int)param_1) * 3.141592
  ;
  FUN_1402d0260(fVar3 + fVar3);
  return;
}
