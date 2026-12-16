
/* Background_DigitalRain::SetScale(CL_Vec2<float>) */

void __thiscall Background_DigitalRain::SetScale(Background_DigitalRain *this,float *param_2)

{
  long lVar1;
  float fVar2;
  
  fVar2 = *param_2;
  if ((*(float *)(this + 0x28) != fVar2) || (*(float *)(this + 0x2c) != fVar2)) {
    *(float *)(this + 0x28) = fVar2;
    *(float *)(this + 0x2c) = *param_2;
    lVar1 = GetBaseApp();
    fVar2 = (float)*(int *)(lVar1 + 0x308) / 1000.0;
    *(float *)(this + 0x9c) = fVar2 + fVar2;
  }
  return;
}

