
/* WARNING: Removing unreachable block (ram,0x00b1bb90) */
/* WaterRay::Init(CL_Vec2<float>) */

void __thiscall WaterRay::Init(WaterRay *this,float *param_2)

{
  undefined4 uVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float local_50;
  
                    /* try { // try from 00b1bab0 to 00c1bac3 has its CatchHandler @ 00b1c00c */
                    /* try { // try from 00b1bac4 to 00c1bad3 has its CatchHandler @ 00b1c014 */
  GetScreenSize();
  GetScreenSize();
  uVar1 = RandomRangeFloat(0.0,local_50);
  *(undefined4 *)(this + 4) = uVar1;
                    /* try { // try from 00b1bb04 to 00c1bb0b has its CatchHandler @ 00b1be10 */
                    /* try { // try from 00b1bb0c to 00c1bb1f has its CatchHandler @ 00b1c184 */
  *(undefined4 *)(this + 0xc) = 0x43af0000;
  fVar2 = (float)RandomRangeFloat(1.0,4.0);
  fVar4 = *param_2;
  *(float *)(this + 0x10) = fVar2 * fVar4;
                    /* try { // try from 00b1bb30 to 00c1bb3b has its CatchHandler @ 00b1bf1c */
  fVar3 = (float)RandomRangeFloat(0.7,3.0);
  fVar3 = fVar2 * fVar4 * fVar3;
                    /* try { // try from 00b1bb3c to 00c1bb4b has its CatchHandler @ 00b1c1cc */
  *(float *)(this + 0x14) = fVar3;
  *(float *)(this + 8) = fVar3 * -10.0;
                    /* try { // try from 00b1bb54 to 00c1bb63 has its CatchHandler @ 00b1c09c */
  *(undefined4 *)(this + 0x1c) = 0;
  *(undefined4 *)(this + 0x24) = 0;
  uVar1 = RandomRangeFloat(0.2,1.0);
  *(undefined4 *)this = 1;
  *(undefined4 *)(this + 0x20) = uVar1;
                    /* try { // try from 00b1bb88 to 00c1bba3 has its CatchHandler @ 00b1c25c */
  return;
}

