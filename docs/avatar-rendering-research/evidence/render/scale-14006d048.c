
void FUN_14006d048(float *param_1,int param_2,float *param_3)

{
  float fVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  
  fVar6 = *param_3;
  fVar1 = param_3[1];
  *param_3 = fVar6 - 1.0;
  param_3[1] = fVar1 - 1.0;
  fVar2 = param_1[2];
  fVar3 = *param_1;
  fVar4 = param_1[3];
  fVar5 = param_1[1];
  fVar7 = (fVar2 - fVar3) * (fVar6 - 1.0);
  fVar6 = (fVar4 - fVar5) * (fVar1 - 1.0);
  if (param_2 != 0) {
    if (param_2 != 1) {
      if (param_2 == 2) {
        fVar7 = fVar7 * 0.5;
        param_1[2] = fVar7 + fVar2;
LAB_14006d18c:
        *param_1 = fVar3 - fVar7;
        param_1[1] = fVar5 - fVar6;
        return;
      }
      if (param_2 == 3) {
LAB_14006d168:
        *param_1 = fVar3 - fVar7;
        param_1[3] = fVar4 + fVar6;
        return;
      }
      if (param_2 == 4) {
        param_1[1] = fVar5 - fVar6;
      }
      else {
        if (param_2 == 5) {
          fVar7 = fVar7 * 0.5;
          param_1[2] = fVar7 + fVar2;
          goto LAB_14006d168;
        }
        if (param_2 != 6) {
          if (param_2 != 7) {
            if (param_2 != 8) {
              FUN_140006740("Unknown alignment");
              return;
            }
            *param_1 = fVar3 - fVar7;
            param_1[1] = fVar5 - fVar6 * 0.5;
            param_1[3] = fVar6 * 0.5 + fVar4;
            return;
          }
          goto LAB_14006d18c;
        }
        param_1[1] = fVar5 - fVar6 * 0.5;
        param_1[3] = fVar6 * 0.5 + fVar4;
      }
      goto LAB_14006d1c5;
    }
    fVar7 = fVar7 * 0.5;
    fVar6 = fVar6 * 0.5;
    *param_1 = fVar3 - fVar7;
    param_1[1] = fVar5 - fVar6;
  }
  param_1[3] = fVar4 + fVar6;
LAB_14006d1c5:
  param_1[2] = fVar2 + fVar7;
  return;
}


