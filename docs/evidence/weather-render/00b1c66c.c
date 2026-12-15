
/* WarpStar::Update(float) */

void __thiscall WarpStar::Update(WarpStar *this,float param_1)

{
  float fVar1;
  float fVar2;
  
  fVar2 = *(float *)(this + 4);
  fVar1 = *(float *)(this + 0x10) + *(float *)(this + 0x18) * param_1;
  if (360.0 <= fVar1) {
    fVar1 = fVar1 + -360.0;
  }
  if (fVar1 <= 0.0) {
    fVar1 = 0.0;
  }
  *(float *)(this + 4) = *(float *)(this + 0xc) + fVar2;
  *(float *)(this + 0x10) = fVar1;
  if (*(float *)(this + 0xc) + fVar2 < -100.0) {
    Init(this,false);
    return;
  }
  return;
}

