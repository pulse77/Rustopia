/* Background_City::Update() */

void __thiscall Background_City::Update(Background_City *this)

{
  Raindrop *this_00;
  long lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;

  lVar1 = GetBaseApp();
                    /* try { // try from 00b0099c to 00c009af has its CatchHandler @ 00b02e28 */
                    /* try { // try from 00b009b4 to 00c009cb has its CatchHandler @ 00b029d4 */
  fVar2 = (float)*(int *)(lVar1 + 0x308) / 1000.0;
  fVar3 = fVar2 * 100.0;
                    /* try { // try from 00b009d4 to 00c009e7 has its CatchHandler @ 00b02e2c */
  fVar5 = *(float *)(this + 0x168) + fVar3 * 0.1;
                    /* try { // try from 00b009e8 to 00c00a6b has its CatchHandler @ 00b02a84 */
  fVar4 = *(float *)(this + 0x16c) + fVar3 * 0.2;
  fVar3 = fVar3 * 0.3 + *(float *)(this + 0x170);
  *(float *)(this + 0x168) = fVar5;
  *(float *)(this + 0x16c) = fVar4;
  *(float *)(this + 0x170) = fVar3;
  if (512.0 <= fVar5) {
    *(float *)(this + 0x168) = fVar5 + -512.0;
  }
  if (512.0 <= fVar4) {
    *(float *)(this + 0x16c) = fVar4 + -512.0;
  }
  if (512.0 <= fVar3) {
    *(float *)(this + 0x170) = fVar3 + -512.0;
  }
  lVar1 = 0;
  do {
    this_00 = (Raindrop *)(*(long *)(this + 0x178) + lVar1);
    fVar3 = fVar2 * 600.0 + *(float *)(this_00 + 4);
    *(float *)this_00 = *(float *)this_00 - fVar2 * 200.0 * (*(float *)(this_00 + 0xc) * 0.5 + 0.5);
    *(float *)(this_00 + 4) = fVar3;
                    /* try { // try from 00b00a8c to 00c00a9f has its CatchHandler @ 00b02e64 */
    if (*(float *)(this + 0x24) < fVar3) {
      Raindrop::Init(this_00,true);
    }
                    /* try { // try from 00b00aa0 to 00c00ab3 has its CatchHandler @ 00b029dc */
    lVar1 = lVar1 + 0x10;
  } while (lVar1 != 0xc80);
  return;
}
