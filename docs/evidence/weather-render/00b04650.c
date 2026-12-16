
/* WARNING: Removing unreachable block (ram,0x00b047f0) */
/* SpookyBat::Init(float, float, float, float) */

void __thiscall
SpookyBat::Init(SpookyBat *this,float param_1,float param_2,float param_3,float param_4)

{
  float fVar1;
  float fVar2;
  undefined4 uVar3;
  float fVar4;
  float __x;
  float fVar5;
  float local_70;
  
  fVar4 = param_3 + 360.0;
  if (0.0 <= param_3) {
    fVar4 = param_3;
  }
  if (360.0 <= fVar4) {
    fVar4 = fVar4 + -360.0;
  }
  GetScreenSize();
  fVar5 = local_70 * 0.0009765625;
  fVar1 = (float)RandomRangeFloat(fVar5 * -5.0,fVar5 * 5.0);
  *(float *)this = fVar1 + param_1;
  fVar1 = (float)RandomRangeFloat(fVar5 * -5.0,fVar5 * 5.0);
  *(float *)(this + 4) = fVar1 + param_2;
  *(float *)(this + 8) = param_4;
  fVar1 = (float)RandomRangeFloat(5.0,10.0);
  __x = (fVar4 * 3.1415927) / 180.0;
  fVar2 = cosf(__x);
  *(float *)(this + 0xc) = fVar1 * fVar5 * fVar2;
  fVar2 = sinf(__x);
  *(float *)(this + 0x10) = fVar1 * fVar5 * fVar2;
  uVar3 = RandomRangeFloat(0.0,1.0);
  *(undefined4 *)(this + 0x14) = uVar3;
  fVar1 = (float)RandomRangeFloat(fVar4 + 90.0 + -30.0,fVar4 + 90.0 + 30.0);
  *(float *)(this + 0x18) = fVar1;
  *(float *)(this + 0x20) = fVar4;
  if (360.0 <= fVar1) {
    *(float *)(this + 0x18) = fVar1 + -360.0;
  }
  fVar4 = (float)RandomRangeFloat(0.5,1.0);
  *(float *)(this + 0x1c) = fVar5 * fVar4;
  return;
}

