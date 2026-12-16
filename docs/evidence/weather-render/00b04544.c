
/* SpookyBat::Update() */

void __thiscall SpookyBat::Update(SpookyBat *this)

{
  long lVar1;
  float fVar2;
  float fVar3;
  
  if (0.0 <= *(float *)(this + 8)) {
    lVar1 = GetBaseApp();
    fVar3 = (float)*(int *)(lVar1 + 0x308) / 1000.0;
    if (*(float *)(this + 8) <= 0.0) {
      *(float *)this = *(float *)(this + 0xc) + *(float *)this;
      *(float *)(this + 4) = *(float *)(this + 0x10) + *(float *)(this + 4);
      *(float *)(this + 0x10) = *(float *)(this + 0x10) + fVar3 * -2.0;
      TurnAngleToward_Degrees((float *)(this + 0x18),*(float *)(this + 0x20),fVar3 * 45.0);
      fVar2 = fVar3 * 4.0 + *(float *)(this + 0x14);
      *(float *)(this + 0x1c) = fVar3 * 0.25 + *(float *)(this + 0x1c);
      *(float *)(this + 0x14) = fVar2;
      if (1.0 <= fVar2) {
        do {
          fVar2 = fVar2 + -1.0;
        } while (1.0 <= fVar2);
        *(float *)(this + 0x14) = fVar2;
      }
      if (*(float *)(this + 4) < -32.0) {
        *(undefined4 *)(this + 8) = 0xbf800000;
      }
    }
    else {
      fVar3 = *(float *)(this + 8) - fVar3;
      *(float *)(this + 8) = fVar3;
      if (fVar3 < 0.0) {
        *(undefined4 *)(this + 8) = 0;
      }
    }
  }
  return;
}

