
/* WolfHead::Update(float) */

void __thiscall WolfHead::Update(WolfHead *this,float param_1)

{
  WolfHead WVar1;
  undefined4 uVar2;
  float fVar3;
  
                    /* catch() { ... } // from try @ 00b37468 with catch @ 00b372ac */
  WVar1 = this[0x15];
  if (WVar1 == (WolfHead)0x2) {
    fVar3 = *(float *)(this + 8) + param_1 * -0.25;
    *(float *)(this + 4) = param_1 * 5.0 + *(float *)(this + 4);
    *(float *)(this + 8) = fVar3;
    if (fVar3 <= 0.0) {
      this[0x15] = (WolfHead)0x0;
      uVar2 = RandomRangeFloat(0.0,5.0);
                    /* try { // try from 00b3732c to 00c37467 has its CatchHandler @ 00b374c4 */
      *(undefined4 *)(this + 0x10) = uVar2;
      uVar2 = RandomRangeFloat(0.0,1024.0);
      *(undefined4 *)this = uVar2;
      uVar2 = RandomRangeFloat(256.0,1024.0);
      *(undefined4 *)(this + 4) = uVar2;
      uVar2 = RandomRangeFloat(0.5,1.0);
      *(undefined4 *)(this + 0xc) = uVar2;
      *(undefined4 *)(this + 8) = 0;
      this[0x14] = (WolfHead)(*(float *)this < 512.0);
    }
  }
  else if (WVar1 == (WolfHead)0x1) {
    fVar3 = param_1 / 3.0 + *(float *)(this + 8);
    *(float *)(this + 4) = *(float *)(this + 4) + param_1 * -7.0;
    *(float *)(this + 8) = fVar3;
    if (1.0 <= fVar3) {
      *(undefined4 *)(this + 8) = 0x3f800000;
      this[0x15] = (WolfHead)0x2;
    }
  }
  else if ((WVar1 == (WolfHead)0x0) &&
          (fVar3 = *(float *)(this + 0x10), *(float *)(this + 0x10) = fVar3 - param_1,
          fVar3 - param_1 <= 0.0)) {
    this[0x15] = (WolfHead)0x1;
    *(undefined4 *)(this + 0x10) = 0x40400000;
  }
  return;
}

