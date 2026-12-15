
/* Background_Pineapple::SetScale(CL_Vec2<float>) */

void __thiscall Background_Pineapple::SetScale(Background_Pineapple *this,float *param_2)

{
  long lVar1;
  float fVar2;
  
                    /* catch() { ... } // from try @ 00b30c2c with catch @ 00b31884 */
  fVar2 = *param_2;
  if ((*(float *)(this + 0x28) != fVar2) || (*(float *)(this + 0x2c) != fVar2)) {
    *(float *)(this + 0x28) = fVar2;
    *(float *)(this + 0x2c) = *param_2;
    lVar1 = GetBaseApp();
                    /* catch() { ... } // from try @ 00b30d28 with catch @ 00b318bc */
    fVar2 = (float)*(int *)(lVar1 + 0x308) / 1000.0;
    *(float *)(this + 0xa4) = fVar2 + fVar2;
  }
  return;
}

