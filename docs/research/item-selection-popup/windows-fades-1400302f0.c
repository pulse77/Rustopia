void FUN_1400302f0(undefined4 *param_1,float *param_2,float param_3)

{
  longlong lVar1;
  float fVar2;
  float fVar3;

  *param_1 = 0;
  lVar1 = FUN_1400a2050();
  fVar2 = (float)FUN_14005ef08(lVar1 + 0x3a0,0x3f800000);
  fVar3 = (float)FUN_14008fc78();
  fVar2 = (fVar3 / param_3) / fVar2;
  *param_2 = fVar2;
  if (1.0 < fVar2) {
    *param_1 = 1;
    lVar1 = FUN_1400a2050();
    fVar3 = (float)FUN_14005ef08(lVar1 + 0x530,0x3f800000);
    fVar2 = (float)FUN_14008fc78();
    *param_2 = (fVar2 / param_3) / fVar3;
  }
  return;
}
