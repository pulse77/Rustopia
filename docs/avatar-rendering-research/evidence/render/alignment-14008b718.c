
float * FUN_14008b718(float *param_1,float *param_2,int param_3)

{
  if (param_3 == 0) {
LAB_14008b7c6:
    param_1[0] = 0.0;
    param_1[1] = 0.0;
    return param_1;
  }
  if (param_3 == 1) {
    *param_1 = *param_2 * 0.5;
    goto LAB_14008b75c;
  }
  if (param_3 != 2) {
    if (param_3 == 3) {
      *param_1 = *param_2;
    }
    else {
      if (param_3 == 4) {
        *param_1 = 0.0;
        goto LAB_14008b774;
      }
      if (param_3 != 5) {
        if (param_3 == 6) {
          *param_1 = 0.0;
        }
        else {
          if (param_3 == 7) {
            *param_1 = *param_2;
            goto LAB_14008b774;
          }
          if (param_3 != 8) goto LAB_14008b7c6;
          *param_1 = *param_2;
        }
LAB_14008b75c:
        param_1[1] = param_2[1] * 0.5;
        return param_1;
      }
      *param_1 = *param_2 * 0.5;
    }
    param_1[1] = 0.0;
    return param_1;
  }
  *param_1 = *param_2 * 0.5;
LAB_14008b774:
  param_1[1] = param_2[1];
  return param_1;
}


