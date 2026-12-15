
/* Background_Jungle::ApplyParallax(float, CL_Vec2<float>) */

void Background_Jungle::ApplyParallax(float *param_1_00,float param_1,long param_3,float *param_4)

{
  float fVar1;
  float fVar2;
  
  fVar1 = *(float *)(param_3 + 0x1df0);
  fVar2 = param_4[1];
  *param_1_00 = (*(float *)(param_3 + 0x1dec) - *param_4) * param_1;
  param_1_00[1] = (fVar1 - fVar2) * param_1;
  return;
}

