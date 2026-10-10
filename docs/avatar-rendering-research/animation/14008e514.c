
void FUN_14008e514(float *param_1,float param_2,float param_3)

{
  bool bVar1;
  float fVar2;
  
  fVar2 = *param_1;
  if (fVar2 <= param_2) {
    fVar2 = fVar2 + param_3;
    bVar1 = fVar2 < param_2;
  }
  else {
    fVar2 = fVar2 - param_3;
    bVar1 = param_2 < fVar2;
  }
  *param_1 = fVar2;
  if (!bVar1 && param_2 != fVar2) {
    *param_1 = param_2;
  }
  return;
}


