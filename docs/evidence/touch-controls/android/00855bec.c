/* GetAlignmentOffset(CL_Vec2<float> const&, eAlignment) */
void GetAlignmentOffset(float *param_1_00,float *param_1,undefined4 param_3)
{
  float fVar1;
  switch(param_3) {
  default:
    param_1_00[0] = 0.0;
    param_1_00[1] = 0.0;
    return;
  case 1:
    fVar1 = param_1[1];
    *param_1_00 = *param_1 * 0.5;
    param_1_00[1] = fVar1 * 0.5;
    return;
  case 2:
    *param_1_00 = *param_1 * 0.5;
    break;
  case 3:
    *param_1_00 = *param_1;
    param_1_00[1] = 0.0;
    return;
  case 4:
    *param_1_00 = 0.0;
    break;
  case 5:
    fVar1 = *param_1;
    param_1_00[1] = 0.0;
    *param_1_00 = fVar1 * 0.5;
    return;
  case 6:
    fVar1 = param_1[1];
    *param_1_00 = 0.0;
    param_1_00[1] = fVar1 * 0.5;
    return;
  case 7:
    *param_1_00 = *param_1;
    break;
  case 8:
    fVar1 = param_1[1];
    *param_1_00 = *param_1;
    param_1_00[1] = fVar1 * 0.5;
    return;
  }
  param_1_00[1] = param_1[1];
  return;
}