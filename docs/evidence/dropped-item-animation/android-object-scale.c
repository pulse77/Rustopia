/* WorldObject::GetScaleEffect() */

float __thiscall WorldObject::GetScaleEffect(WorldObject *this)

{
  BaseApp *pBVar1;
  uint uVar2;
  uint uVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  float fVar7;
  float fVar8;

  iVar6 = *(int *)(this + 0x1c);
  if (iVar6 == 0) {
    uVar2 = *(uint *)(this + 0x18);
    fVar8 = 1.0;
    if (uVar2 != 0) {
      pBVar1 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar1);
      uVar3 = GetTick();
      if ((float)uVar3 <= (float)uVar2 + 630.0) {
        pBVar1 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(pBVar1);
        iVar4 = GetTick();
        iVar6 = *(int *)(this + 0x18);
        pBVar1 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(pBVar1);
        iVar5 = GetTick();
        fVar8 = ((float)(uint)(iVar4 - iVar6) / 630.0) *
                ((float)(uint)(iVar5 - *(int *)(this + 0x18)) / 630.0);
      }
    }
  }
  else {
    pBVar1 = (BaseApp *)GetBaseApp();
    BaseApp::GetActiveTimingSystem(pBVar1);
    uVar2 = GetTick();
    if (iVar6 + 3000U < uVar2) {
      *(undefined4 *)(this + 0x1c) = 0;
      this[0x13] = (WorldObject)((byte)this[0x13] & 0xfe);
      fVar8 = 1.0;
    }
    else if (((byte)this[0x13] & 1) == 0) {
      fVar8 = 0.995;
    }
    else {
      pBVar1 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar1);
      iVar6 = GetTick();
      fVar7 = (float)(uint)(iVar6 - *(int *)(this + 0x1c)) / 1000.0;
      fVar8 = 0.0;
      if (fVar7 <= 1.0) {
        fVar8 = 1.0 - fVar7;
      }
    }
  }
  return fVar8;
}
