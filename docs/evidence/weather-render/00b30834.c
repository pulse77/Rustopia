
/* BkgdPineapple::Init(CL_Rectf, int, float) */

void __thiscall BkgdPineapple::Init(float param_1,BkgdPineapple *this,float *param_3,int param_4)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  float fVar4;
  float fVar5;
  
                    /* try { // try from 00b3083c to 00c30843 has its CatchHandler @ 00b31b78 */
                    /* try { // try from 00b30844 to 00c3085b has its CatchHandler @ 00b30534 */
                    /* try { // try from 00b3085c to 00c3085f has its CatchHandler @ 00b31b80 */
                    /* try { // try from 00b30860 to 00c3086f has its CatchHandler @ 00b30534 */
  iVar1 = RandomRange(0,4);
                    /* try { // try from 00b30870 to 00c30883 has its CatchHandler @ 00b31b94 */
  fVar4 = param_3[2];
  fVar5 = *param_3;
  uVar3 = RandomRangeFloat(0.0,360.0);
                    /* try { // try from 00b30888 to 00c308b7 has its CatchHandler @ 00b3192c */
  *(undefined4 *)(this + 0x10) = uVar3;
  uVar3 = RandomRangeFloat(-720.0,720.0);
  *(undefined4 *)(this + 0x14) = uVar3;
  iVar2 = Random(2);
  this[0x1c] = (BkgdPineapple)(iVar2 == 0);
  iVar2 = Random(2);
  if (param_4 == -1) {
    fVar4 = (float)RandomRangeFloat(*param_3,param_3[2]);
                    /* try { // try from 00b30918 to 00c30937 has its CatchHandler @ 00b30534 */
  }
  else {
                    /* try { // try from 00b308c8 to 00c308db has its CatchHandler @ 00b31b9c */
    if (iVar2 != 0) {
      param_4 = iVar1;
    }
    fVar4 = (fVar4 - fVar5) * 0.0625;
                    /* try { // try from 00b308dc to 00c30917 has its CatchHandler @ 00b31964 */
    if (param_4 == 2) {
      fVar4 = *param_3 - fVar4;
    }
    else {
      if (param_4 == 1) {
        uVar3 = RandomRangeFloat(*param_3,param_3[2]);
        *(undefined4 *)this = uVar3;
                    /* try { // try from 00b30938 to 00c3094b has its CatchHandler @ 00b31ba4 */
        fVar4 = fVar4 + param_3[3];
        goto LAB_00b3095c;
      }
      if (param_4 == 0) {
        uVar3 = RandomRangeFloat(*param_3,param_3[2]);
        *(undefined4 *)this = uVar3;
        fVar4 = param_3[1] - fVar4;
        goto LAB_00b3095c;
      }
      fVar4 = fVar4 + param_3[2];
    }
  }
  *(float *)this = fVar4;
                    /* try { // try from 00b30950 to 00c3096f has its CatchHandler @ 00b317c8 */
  fVar4 = (float)RandomRangeFloat(param_3[1],param_3[3]);
LAB_00b3095c:
  *(float *)(this + 4) = fVar4;
  uVar3 = RandomRangeFloat(-20.0,20.0);
  *(undefined4 *)(this + 8) = uVar3;
                    /* try { // try from 00b30970 to 00c309d3 has its CatchHandler @ 00b30534 */
  uVar3 = RandomRangeFloat((param_1 * 3.0) / 5.0 + -5.0,param_1 + 5.0);
  *(undefined4 *)(this + 0xc) = uVar3;
  return;
}

