
void FUN_14008bba4(float *param_1,float param_2,float param_3)

{
  float fVar1;
  float fVar2;
  
  fVar1 = ABS(param_2 - *param_1);
  fVar2 = fVar1;
  if (param_3 <= fVar1) {
    fVar2 = param_3;
  }
  if (180.0 <= fVar1) {
    fVar1 = *param_1;
    if (fVar1 <= param_2) {
      fVar1 = fVar1 - fVar2;
      *param_1 = fVar1;
      if (0.0 <= fVar1) {
        return;
      }
      fVar1 = fVar1 + 360.0;
    }
    else {
      fVar1 = fVar1 + fVar2;
      *param_1 = fVar1;
      if (fVar1 < 360.0) {
        return;
      }
      do {
        fVar1 = fVar1 + -360.0;
      } while (360.0 <= fVar1);
    }
    *param_1 = fVar1;
  }
  else {
    fVar1 = *param_1;
    if (param_2 <= fVar1) {
      fVar1 = fVar1 - fVar2;
    }
    else {
      fVar1 = fVar1 + fVar2;
    }
    *param_1 = fVar1;
  }
  return;
}


