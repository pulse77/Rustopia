
/* Background_NightSnow::SetScale(CL_Vec2<float>) */

void __thiscall Background_NightSnow::SetScale(Background_NightSnow *this,float *param_2)

{
  long lVar1;
  float fVar2;
  
                    /* try { // try from 00b0c680 to 00c0c687 has its CatchHandler @ 00b0d04c */
  fVar2 = *param_2;
                    /* try { // try from 00b0c690 to 00c0c697 has its CatchHandler @ 00b0d054 */
  if ((*(float *)(this + 0x28) != fVar2) || (*(float *)(this + 0x2c) != fVar2)) {
    *(float *)(this + 0x28) = fVar2;
    *(float *)(this + 0x2c) = *param_2;
    lVar1 = GetBaseApp();
    fVar2 = (float)*(int *)(lVar1 + 0x308) / 1000.0;
    *(float *)(this + 0x9c) = fVar2 + fVar2;
  }
                    /* try { // try from 00b0c6cc to 00c0c6d3 has its CatchHandler @ 00b0d05c */
                    /* try { // try from 00b0c6d4 to 00c0c703 has its CatchHandler @ 00b0d064 */
  return;
}

