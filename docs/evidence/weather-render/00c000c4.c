
/* Background_Mascot::SetScale(CL_Vec2<float>) */

void __thiscall Background_Mascot::SetScale(Background_Mascot *this,float *param_2)

{
  long lVar1;
  float fVar2;
  float fVar3;
  
  fVar2 = *param_2;
  if ((*(float *)(this + 0x28) != fVar2) || (*(float *)(this + 0x2c) != fVar2)) {
    *(float *)(this + 0x28) = fVar2;
    fVar3 = fVar2 * 0.6;
    if (*(int *)(this + 0x270) == 0) {
      fVar3 = fVar2;
    }
    *(float *)(this + 0x2c) = *param_2;
    *(float *)(this + 0x2a8) = fVar3;
    lVar1 = GetBaseApp();
    fVar2 = (float)*(int *)(lVar1 + 0x308) / 1000.0;
    *(float *)(this + 0x278) = fVar2 + fVar2;
  }
  return;
}

