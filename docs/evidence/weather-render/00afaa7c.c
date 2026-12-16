
/* Cloud::Update(Background*, eCloudMoveType, eCloudTintType) */

void __thiscall Cloud::Update(Cloud *this,long param_1,undefined4 param_3,undefined4 param_4)

{
  long lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  
                    /* try { // try from 00afaa80 to 00bfaaaf has its CatchHandler @ 00afed40 */
  fVar4 = *(float *)(this + 8);
  lVar1 = GetBaseApp();
  fVar4 = *(float *)this + fVar4 * *(float *)(lVar1 + 0x30c);
  *(float *)this = fVar4;
                    /* try { // try from 00afaac8 to 00bfab13 has its CatchHandler @ 00afd64c */
  fVar2 = *(float *)(this + 0x10);
  fVar3 = *(float *)(param_1 + 0x30);
  if ((fVar4 < (fVar3 + *(float *)(param_1 + 0x28) * -197.0 * fVar2) / fVar2) ||
     ((fVar3 + (*(float *)(param_1 + 0x38) - fVar3) * 1.4) / fVar2 < fVar4)) {
                    /* try { // try from 00afab14 to 00bfab27 has its CatchHandler @ 00afdcfc */
    Init(this,param_1,param_3,param_4);
                    /* try { // try from 00afab28 to 00bfab3b has its CatchHandler @ 00afdd04 */
                    /* try { // try from 00afab3c to 00bfab4f has its CatchHandler @ 00afdd0c */
    *(float *)this =
         (*(float *)(param_1 + 0x30) +
         (*(float *)(param_1 + 0x38) - *(float *)(param_1 + 0x30)) * 1.2) / *(float *)(this + 0x10);
  }
                    /* try { // try from 00afab50 to 00bfab63 has its CatchHandler @ 00afdd14 */
  return;
}

