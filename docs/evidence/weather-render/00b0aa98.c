
/* Background_GrowchHappy::SetScale(CL_Vec2<float>) */

void __thiscall Background_GrowchHappy::SetScale(Background_GrowchHappy *this,float *param_2)

{
  long lVar1;
  float fVar2;
  
  fVar2 = *param_2;
  if ((*(float *)(this + 0x28) != fVar2) || (*(float *)(this + 0x2c) != fVar2)) {
    *(float *)(this + 0x28) = fVar2;
                    /* catch() { ... } // from try @ 00b0a91c with catch @ 00b0aac8 */
    *(float *)(this + 0x2c) = *param_2;
                    /* catch() { ... } // from try @ 00b0a930 with catch @ 00b0aad0 */
    lVar1 = GetBaseApp();
                    /* catch() { ... } // from try @ 00b0a944 with catch @ 00b0aad8 */
    fVar2 = (float)*(int *)(lVar1 + 0x308) / 1000.0;
    *(float *)(this + 0x9c) = fVar2 + fVar2;
  }
  return;
}

