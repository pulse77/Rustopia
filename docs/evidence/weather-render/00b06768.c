
/* Background_Snow::SetScale(CL_Vec2<float>) */

void __thiscall Background_Snow::SetScale(Background_Snow *this,float *param_2)

{
  long lVar1;
  float fVar2;
  
                    /* catch() { ... } // from try @ 00b05e58 with catch @ 00b0676c */
  fVar2 = *param_2;
  if ((*(float *)(this + 0x28) != fVar2) || (*(float *)(this + 0x2c) != fVar2)) {
    *(float *)(this + 0x28) = fVar2;
    *(float *)(this + 0x2c) = *param_2;
    lVar1 = GetBaseApp();
                    /* catch() { ... } // from try @ 00b05718 with catch @ 00b067a4 */
                    /* catch() { ... } // from try @ 00b05758 with catch @ 00b067ac */
                    /* catch() { ... } // from try @ 00b05808 with catch @ 00b067b4 */
    fVar2 = (float)*(int *)(lVar1 + 0x308) / 1000.0;
    *(float *)(this + 0x9c) = fVar2 + fVar2;
  }
                    /* catch() { ... } // from try @ 00b05850 with catch @ 00b067c8 */
  return;
}

