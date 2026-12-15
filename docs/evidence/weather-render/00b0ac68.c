/* Growch2::Update() */

void __thiscall Growch2::Update(Growch2 *this)

{
  int iVar1;
  int iVar2;
  long lVar3;
  NetObjectManager *this_00;
  long lVar4;
  float fVar5;
  float fVar6;
  float fVar7;

  lVar3 = GetBaseApp();
  fVar7 = (float)*(int *)(lVar3 + 0x308) / 1000.0;
  fVar5 = *(float *)(this + 0x1b8) + fVar7;
  fVar6 = 3.0;
  if (fVar5 <= 3.0) {
                    /* try { // try from 00b0acc4 to 00c0acd7 has its CatchHandler @ 00b0aecc */
    *(float *)(this + 0x1b8) = fVar5;
    fVar6 = fVar5;
    goto joined_r0x00b0acd0;
  }
  *(undefined4 *)(this + 0x1b8) = 0x40400000;
  do {
    *(float *)(this + 0x1b8) = fVar6 + -0.5;
    this_00 = (NetObjectManager *)GetNetObjMgr();
    lVar3 = NetObjectManager::GetRandomAvatar(this_00);
    if (lVar3 != 0) {
      lVar4 = GetWorldRenderer();
                    /* try { // try from 00b0acfc to 00c0ad0f has its CatchHandler @ 00b0af0c */
      fVar6 = *(float *)(this + 0x1bc);
      iVar1 = RandomRange(-0x28,0x28);
                    /* try { // try from 00b0ad10 to 00c0ad1f has its CatchHandler @ 00b0af10 */
      fVar5 = *(float *)(this + 0x1c0);
      iVar2 = RandomRange(-0x50,-0x28);
                    /* try { // try from 00b0ad4c to 00c0ad5f has its CatchHandler @ 00b0ad64 */
      ParticleSystem::Add((ParticleSystem *)(fVar6 + (float)iVar1),fVar5 + (float)iVar2,0,
                          (float)*(int *)(lVar3 + 0x30),0,lVar4 + 200,0xd,0);
    }
    fVar6 = *(float *)(this + 0x1b8);
joined_r0x00b0acd0:
  } while (0.5 < fVar6);
                    /* try { // try from 00b0ad60 to 00c0adaf has its CatchHandler @ 00b0abd8 */
                    /* catch() { ... } // from try @ 00b0ad4c with catch @ 00b0ad64 */
  fVar6 = *(float *)(this + 0x1c4) + fVar7 * *(float *)(this + 0x1c8);
  *(float *)(this + 0x1c4) = fVar6;
  if (fVar6 <= 10.0) {
    if (-50.0 <= fVar6) {
                    /* try { // try from 00b0adc0 to 00c0af77 has its CatchHandler @ 00b0abd8 */
      if (-20.0 <= fVar6) goto LAB_00b0add8;
    }
    else {
                    /* try { // try from 00b0adb0 to 00c0adbf has its CatchHandler @ 00b0aec8 */
      *(undefined8 *)(this + 0x1c4) = 0x42f00000c2480000;
      fVar6 = -50.0;
    }
    *(undefined8 *)(this + 0x1cc) = 0;
  }
  else {
    *(undefined8 *)(this + 0x1c4) = 0xc2f0000041200000;
    fVar6 = 10.0;
LAB_00b0add8:
    fVar5 = (fVar6 + 20.0) * -0.25;
    *(float *)(this + 0x1cc) = fVar5;
    *(float *)(this + 0x1d0) = fVar5;
  }
  *(float *)(this + 0x1dc) = fVar6 / 6.0;
  return;
}
