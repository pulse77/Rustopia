/* WARNING: Removing unreachable block (ram,0x00b1baa8) */
/* Background_Undersea::Update() */

void __thiscall Background_Undersea::Update(Background_Undersea *this)

{
  long lVar1;
  Background_Undersea *pBVar2;
  undefined4 uVar3;
  float fVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float local_60;

                    /* try { // try from 00b1b88c to 00c1b893 has its CatchHandler @ 00b1be10 */
                    /* try { // try from 00b1b894 to 00c1b8a7 has its CatchHandler @ 00b1c094 */
                    /* try { // try from 00b1b8a8 to 00c1b8b7 has its CatchHandler @ 00b1c0ac */
  lVar1 = GetBaseApp();
  fVar4 = *(float *)(this + 0x610);
  fVar7 = (float)*(int *)(lVar1 + 0x308) / 1000.0;
  *(float *)(this + 0x610) = fVar4 - fVar7;
  if (fVar4 - fVar7 <= 0.0) {
                    /* try { // try from 00b1b8e8 to 00c1b8ef has its CatchHandler @ 00b1be10 */
                    /* try { // try from 00b1b8f0 to 00c1b903 has its CatchHandler @ 00b1c264 */
    uVar3 = RandomRangeFloat(0.05,0.5);
    lVar1 = 0;
    *(undefined4 *)(this + 0x610) = uVar3;
    pBVar2 = this + 0x160;
    do {
      if (*(int *)pBVar2 == 0) {
                    /* try { // try from 00b1b920 to 00c1b92f has its CatchHandler @ 00b1c31c */
        fVar6 = *(float *)(this + 0x28);
        GetScreenSize();
        GetScreenSize();
                    /* try { // try from 00b1b938 to 00c1b947 has its CatchHandler @ 00b1c144 */
        uVar3 = RandomRangeFloat(0.0,local_60);
        *(undefined4 *)(this + lVar1 * 0x28 + 0x164) = uVar3;
        *(undefined4 *)(this + lVar1 * 0x28 + 0x16c) = 0x43af0000;
        fVar4 = (float)RandomRangeFloat(1.0,4.0);
                    /* try { // try from 00b1b96c to 00c1b9cf has its CatchHandler @ 00b1c354 */
        *(float *)(this + lVar1 * 0x28 + 0x170) = fVar6 * fVar4;
        fVar5 = (float)RandomRangeFloat(0.7,3.0);
        fVar5 = fVar6 * fVar4 * fVar5;
        *(float *)(this + lVar1 * 0x28 + 0x174) = fVar5;
        *(float *)(this + lVar1 * 0x28 + 0x168) = fVar5 * -10.0;
        *(undefined4 *)(this + lVar1 * 0x28 + 0x17c) = 0;
        *(undefined4 *)(this + lVar1 * 0x28 + 0x184) = 0;
        uVar3 = RandomRangeFloat(0.2,1.0);
        *(undefined4 *)(this + lVar1 * 0x28 + 0x180) = uVar3;
        *(int *)pBVar2 = 1;
        break;
      }
      lVar1 = lVar1 + 1;
      pBVar2 = pBVar2 + 0x28;
                    /* try { // try from 00b1b914 to 00c1b91f has its CatchHandler @ 00b1bf64 */
    } while (lVar1 < 0x1e);
  }
  lVar1 = 0;
  do {
    if (*(int *)(this + lVar1 + 0x160) != 0) {
                    /* try { // try from 00b1b9e0 to 00c1b9ef has its CatchHandler @ 00b1c394 */
      fVar4 = fVar7 * 0.5 + *(float *)(this + lVar1 + 0x184);
      fVar5 = fVar7 * fVar4;
      *(float *)(this + lVar1 + 0x184) = fVar4;
      if (*(int *)(this + lVar1 + 0x160) == 1) {
        fVar6 = *(float *)(this + lVar1 + 0x17c) + fVar5;
        *(float *)(this + lVar1 + 0x17c) = fVar6;
                    /* try { // try from 00b1b9fc to 00c1ba07 has its CatchHandler @ 00b1c39c */
        *(float *)(this + lVar1 + 0x170) = fVar7 * fVar4 * 0.5 + *(float *)(this + lVar1 + 0x170);
        *(float *)(this + lVar1 + 0x174) = fVar5 + *(float *)(this + lVar1 + 0x174);
        if (*(float *)(this + lVar1 + 0x180) <= fVar6) {
          *(float *)(this + lVar1 + 0x17c) = *(float *)(this + lVar1 + 0x180);
          *(undefined4 *)(this + lVar1 + 0x184) = 0;
          *(undefined4 *)(this + lVar1 + 0x160) = 2;
        }
      }
      else {
        fVar5 = *(float *)(this + lVar1 + 0x17c) - fVar5;
        *(float *)(this + lVar1 + 0x17c) = fVar5;
                    /* try { // try from 00b1ba48 to 00c1ba6f has its CatchHandler @ 00b1bf64 */
        fVar4 = fVar7 * fVar4 * 0.5;
        *(float *)(this + lVar1 + 0x170) = *(float *)(this + lVar1 + 0x170) - fVar4;
        *(float *)(this + lVar1 + 0x174) = *(float *)(this + lVar1 + 0x174) - fVar4;
        if (fVar5 <= 0.0) {
          *(undefined4 *)(this + lVar1 + 0x17c) = 0;
                    /* try { // try from 00b1ba70 to 00c1ba7b has its CatchHandler @ 00b1c414 */
          *(undefined4 *)(this + lVar1 + 0x160) = 0;
        }
      }
    }
    lVar1 = lVar1 + 0x28;
  } while (lVar1 != 0x4b0);
  return;
}
