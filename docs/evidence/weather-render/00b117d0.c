
/* Background_Blocks::SetScale(CL_Vec2<float>) */

void __thiscall Background_Blocks::SetScale(Background_Blocks *this,float *param_2)

{
  float fVar1;
  
                    /* catch() { ... } // from try @ 00b10eb8 with catch @ 00b117d0 */
  fVar1 = *param_2;
                    /* catch() { ... } // from try @ 00b10ecc with catch @ 00b117d8 */
  if ((*(float *)(this + 0x28) != fVar1) || (*(float *)(this + 0x2c) != fVar1)) {
    *(float *)(this + 0x28) = fVar1;
    *(float *)(this + 0x2c) = *param_2;
  }
  return;
}

