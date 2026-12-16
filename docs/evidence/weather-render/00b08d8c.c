
/* Growch::Update() */

void __thiscall Growch::Update(Growch *this)

{
  BaseApp *this_00;
  int iVar1;
  undefined8 uVar2;
  float fVar3;
  float fVar4;
  
  this_00 = (BaseApp *)GetBaseApp();
                    /* catch() { ... } // from try @ 00b08acc with catch @ 00b08da0 */
  iVar1 = BaseApp::GetDeltaTick(this_00);
  fVar3 = (float)iVar1 / (C_ONE_THOUSAND + DAT_015f908c * -0.5);
                    /* catch() { ... } // from try @ 00b08af8 with catch @ 00b08dd8 */
  fVar4 = *(float *)(this + 0x1c0) + *(float *)(this + 0x1c4) * fVar3;
  *(float *)(this + 0x1c0) = fVar4;
  if (fVar4 <= 45.0) {
    if (-45.0 <= fVar4) goto LAB_00b08e14;
    uVar2 = 0x42b40000c2340000;
  }
  else {
    uVar2 = 0xc2b4000042340000;
  }
  *(undefined8 *)(this + 0x1c0) = uVar2;
LAB_00b08e14:
  fVar4 = *(float *)(this + 0x1c8) + fVar3 * *(float *)(this + 0x1d0);
  *(float *)(this + 0x1c8) = fVar4;
  if (fVar4 <= 0.0) {
    if (fVar4 < -8.0) {
      *(undefined4 *)(this + 0x1c8) = 0xc1000000;
      *(undefined4 *)(this + 0x1d0) = 0x42700000;
    }
  }
  else {
    *(undefined4 *)(this + 0x1c8) = 0;
    *(undefined4 *)(this + 0x1d0) = 0xc1a00000;
  }
  fVar4 = *(float *)(this + 0x1cc) + fVar3 * *(float *)(this + 0x1d4);
  *(float *)(this + 0x1cc) = fVar4;
  if (fVar4 <= 0.0) {
    if (fVar4 < -8.0) {
      *(undefined4 *)(this + 0x1cc) = 0xc1000000;
      *(undefined4 *)(this + 0x1d4) = 0x42700000;
    }
  }
  else {
    *(undefined4 *)(this + 0x1cc) = 0;
                    /* try { // try from 00b08e80 to 00c08eaf has its CatchHandler @ 00b08e80
                       catch() { ... } // from try @ 00b08e80 with catch @ 00b08e80
                       catch() { ... } // from try @ 00b08f50 with catch @ 00b08e80
                       catch() { ... } // from try @ 00b0901c with catch @ 00b08e80
                       catch() { ... } // from try @ 00b0905c with catch @ 00b08e80
                       catch() { ... } // from try @ 00b090dc with catch @ 00b08e80
                       catch() { ... } // from try @ 00b09144 with catch @ 00b08e80 */
    *(undefined4 *)(this + 0x1d4) = 0xc1a00000;
  }
                    /* try { // try from 00b08eb0 to 00c08ec3 has its CatchHandler @ 00b093d8 */
  fVar3 = *(float *)(this + 0x1d8) + fVar3 * *(float *)(this + 0x1dc);
  *(float *)(this + 0x1d8) = fVar3;
  if (fVar3 <= 6.0) {
    if (-6.0 <= fVar3) {
      return;
    }
    uVar2 = 0x42080000c0c00000;
  }
  else {
                    /* try { // try from 00b08ec4 to 00c08ed3 has its CatchHandler @ 00b093e0 */
    uVar2 = 0xc180000040c00000;
  }
  *(undefined8 *)(this + 0x1d8) = uVar2;
                    /* try { // try from 00b08ef0 to 00c08f03 has its CatchHandler @ 00b09424 */
  return;
}

