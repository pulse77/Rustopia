/* Background_Spooky::Update() */

void __thiscall Background_Spooky::Update(Background_Spooky *this)

{
  long lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;

  lVar1 = GetBaseApp();
  fVar5 = (float)*(int *)(lVar1 + 0x308) / 1000.0;
  fVar2 = fVar5 * 100.0;
  fVar4 = *(float *)(this + 0xa8) + fVar2 * 0.1;
  fVar3 = *(float *)(this + 0xac) + fVar2 * 0.2;
  fVar2 = fVar2 * 0.3 + *(float *)(this + 0xb0);
  *(float *)(this + 0xa8) = fVar4;
  *(float *)(this + 0xac) = fVar3;
  *(float *)(this + 0xb0) = fVar2;
  if (512.0 <= fVar4) {
    *(float *)(this + 0xa8) = fVar4 + -512.0;
  }
  if (512.0 <= fVar3) {
    *(float *)(this + 0xac) = fVar3 + -512.0;
  }
  if (512.0 <= fVar2) {
    *(float *)(this + 0xb0) = fVar2 + -512.0;
  }
  lVar1 = 0;
  do {
    SpookyBat::Update((SpookyBat *)(*(long *)(this + 0x298) + lVar1));
    lVar1 = lVar1 + 0x28;
  } while (lVar1 != 2000);
  *(float *)(this + 0xb4) = *(float *)(this + 0xb4) - fVar5;
  return;
}
