
/* WaterRay::Update(float) */

void __thiscall WaterRay::Update(WaterRay *this,float param_1)

{
  float fVar1;
  float fVar2;
  float fVar3;
  
  if (*(int *)this != 0) {
    fVar1 = param_1 * 0.5 + *(float *)(this + 0x24);
    fVar2 = fVar1 * param_1;
                    /* try { // try from 00b1bbb4 to 00c1bbc3 has its CatchHandler @ 00b1c29c */
    *(float *)(this + 0x24) = fVar1;
    if (*(int *)this == 1) {
      fVar3 = *(float *)(this + 0x1c) + fVar2;
                    /* try { // try from 00b1bbd0 to 00c1bbdb has its CatchHandler @ 00b1c2a4 */
      *(float *)(this + 0x1c) = fVar3;
      *(float *)(this + 0x10) = *(float *)(this + 0x10) + fVar1 * 0.5 * param_1;
      *(float *)(this + 0x14) = *(float *)(this + 0x14) + fVar2;
      if (*(float *)(this + 0x20) <= fVar3) {
        *(float *)(this + 0x1c) = *(float *)(this + 0x20);
        *(undefined4 *)(this + 0x24) = 0;
        *(undefined4 *)this = 2;
        return;
      }
    }
    else {
      fVar2 = *(float *)(this + 0x1c) - fVar2;
      fVar1 = fVar1 * 0.5 * param_1;
      *(float *)(this + 0x1c) = fVar2;
                    /* try { // try from 00b1bc1c to 00c1bc43 has its CatchHandler @ 00b1bf1c */
      *(float *)(this + 0x10) = *(float *)(this + 0x10) - fVar1;
      *(float *)(this + 0x14) = *(float *)(this + 0x14) - fVar1;
      if (fVar2 <= 0.0) {
        *(undefined4 *)(this + 0x1c) = 0;
        *(undefined4 *)this = 0;
      }
    }
  }
  return;
}

