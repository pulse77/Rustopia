/* NetControllerLocal::OnUpdate() */
void __thiscall NetControllerLocal::OnUpdate(NetControllerLocal *this)
{
  short sVar1;
  long lVar2;
  int iVar3;
  ArcadeInputComponent *pAVar4;
  long lVar5;
  GameLogicComponent *pGVar6;
  BaseApp *pBVar7;
  NetAvatar *pNVar8;
  ulong uVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  undefined4 local_60;
  undefined4 local_5c;
  float local_58;
  float fStack_54;
  bool local_4c;
  bool local_4b;
  bool local_4a;
  bool local_49;
  long local_48;
  lVar2 = ___stack_chk_guard;
                    /* try { // try from 00a81480 to 00b8148b has its CatchHandler @ 00a83fdc */
  local_48 = ___stack_chk_guard;
                    /* try { // try from 00a8148c to 00b816db has its CatchHandler @ 00a812b4 */
  pAVar4 = (ArcadeInputComponent *)GetArcadeComponent();
  ArcadeInputComponent::GetDirectionKeys(pAVar4,&local_49,&local_4a,&local_4b,&local_4c);
  lVar5 = AvatarRenderData::GetClothingItems((AvatarRenderData *)(*(long *)(this + 8) + 0x308));
  sVar1 = *(short *)(lVar5 + 8);
  pGVar6 = (GameLogicComponent *)GetGameLogic();
  lVar5 = GameLogicComponent::GetLocalPlayer(pGVar6);
  if (lVar5 != 0) {
    pGVar6 = (GameLogicComponent *)GetGameLogic();
    lVar5 = GameLogicComponent::GetLocalPlayer(pGVar6);
    if (-1 < *(int *)(lVar5 + 0x1b44)) {
      local_4c = false;
      local_4b = false;
      local_4a = false;
      local_49 = false;
      goto LAB_00a81538;
    }
  }
  if (sVar1 != 0x10a4) goto LAB_00a81538;
  if (local_49 == false) {
    if (local_4a == false) {
      if (*(char *)(*(long *)(this + 8) + 0xd9) != '\0') goto LAB_00a81508;
    }
    else {
      *(undefined1 *)(*(long *)(this + 8) + 0xd9) = 0;
    }
    local_4a = true;
  }
  else {
    *(undefined1 *)(*(long *)(this + 8) + 0xd9) = 1;
LAB_00a81508:
    local_49 = true;
  }
LAB_00a81538:
  fVar12 = 0.0;
  if ((*(int *)(*(long *)(this + 8) + 0x180) == 0) &&
     (fVar12 = 0.0, (*(byte *)(*(long *)(this + 8) + 0x1b9) >> 3 & 1) == 0)) {
    fVar12 = 0.0;
    if (local_49 != false) {
      pBVar7 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar7);
      iVar3 = GetTick();
      if ((sVar1 == 0x10a4) || ((uint)(iVar3 - *(int *)(this + 0x18)) >> 7 < 0x7d)) {
        lVar5 = *(long *)(this + 8);
        fVar12 = *(float *)(lVar5 + 0x1e8) + *(float *)(lVar5 + 500) * -0.5;
        if ((*(uint *)(lVar5 + 0x1bc) & 0x800) == 0) {
          fVar12 = -fVar12;
        }
        fVar12 = fVar12 + 0.0;
        *(byte *)(lVar5 + 0xd9) = (byte)(*(uint *)(lVar5 + 0x1bc) >> 0xb) & 1 ^ 1;
      }
      else {
        pAVar4 = (ArcadeInputComponent *)GetArcadeComponent();
        ArcadeInputComponent::SetDirectionKey(pAVar4,0,0,0);
        fVar12 = 0.0;
      }
    }
    if (local_4a != false) {
      pBVar7 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar7);
      iVar3 = GetTick();
      if ((sVar1 == 0x10a4) || ((uint)(iVar3 - *(int *)(this + 0x1c)) >> 7 < 0x7d)) {
        lVar5 = *(long *)(this + 8);
        fVar10 = *(float *)(lVar5 + 0x1e8) + *(float *)(lVar5 + 500) * -0.5;
        fVar11 = -fVar10;
        if ((*(uint *)(lVar5 + 0x1bc) & 0x800) == 0) {
          fVar11 = fVar10;
        }
        fVar12 = fVar12 + fVar11;
        *(byte *)(lVar5 + 0xd9) = (byte)(*(uint *)(lVar5 + 0x1bc) >> 0xb) & 1;
      }
      else {
        pAVar4 = (ArcadeInputComponent *)GetArcadeComponent();
        ArcadeInputComponent::SetDirectionKey(pAVar4,1,0,0);
      }
    }
  }
  pNVar8 = *(NetAvatar **)(this + 8);
  if (*(int *)(pNVar8 + 0x180) != 1) {
    pNVar8[0x150] = (NetAvatar)0x0;
    NetAvatar::gravity(pNVar8);
    NetAvatar::ProcessAcceleration(*(NetAvatar **)(this + 8),fVar12);
    if (((*(NetAvatar **)(this + 8))[0x150] == (NetAvatar)0x0) &&
       (uVar9 = NetAvatar::CanMessageT4(*(NetAvatar **)(this + 8)), (uVar9 & 1) != 0)) {
      pGVar6 = (GameLogicComponent *)GetGameLogic();
      lVar5 = *(long *)(this + 8);
      local_58 = *(float *)(lVar5 + 0x130) - *(float *)(lVar5 + 0x13c) * 0.5;
      fStack_54 = *(float *)(lVar5 + 0x140) - *(float *)(lVar5 + 0x14c) * 0.5;
      local_60 = *(undefined4 *)(lVar5 + 8);
                    /* try { // try from 00a816dc to 00b816ef has its CatchHandler @ 00a83c30 */
      local_5c = *(undefined4 *)(lVar5 + 0xc);
      GameLogicComponent::MessageHandlerT4(pGVar6,&local_58,&local_60,0xc,0);
    }
  }
  if (this[0x14] == (NetControllerLocal)0x0) {
    pNVar8 = *(NetAvatar **)(this + 8);
    fVar12 = *(float *)(pNVar8 + 0x1b9c) * 0.5;
                    /* try { // try from 00a81730 to 00b81753 has its CatchHandler @ 00a83b48 */
    if (*(float *)(pNVar8 + 0x1b90) - fVar12 != 0.0) {
      *(float *)(pNVar8 + 0x1b90) = fVar12 + 0.0;
                    /* try { // try from 00a81754 to 00b819b7 has its CatchHandler @ 00a812b4 */
      *(float *)(pNVar8 + 0x1b88) = *(float *)(pNVar8 + 0x1b8c) + 0.0;
      *(float *)(pNVar8 + 0x1b80) = *(float *)(pNVar8 + 0x1b8c) * 0.5 + 0.0;
      *(float *)(pNVar8 + 0x1b98) = *(float *)(pNVar8 + 0x1b9c) + 0.0;
      NetAvatar::OnPressedPunchButton(pNVar8);
    }
  }
  else {
                    /* try { // try from 00a816f0 to 00b816ff has its CatchHandler @ 00a83c78 */
    pBVar7 = (BaseApp *)GetBaseApp();
    BaseApp::GetActiveTimingSystem(pBVar7);
    iVar3 = GetTick();
    if ((uint)(iVar3 - *(int *)(this + 0x28)) >> 3 < 0x55f) {
      pNVar8 = *(NetAvatar **)(this + 8);
      if (*(float *)(pNVar8 + 0x1b90) + *(float *)(pNVar8 + 0x1b9c) * -0.5 == 0.0) {
        NetAvatar::OnPressedPunchButton(pNVar8);
      }
    }
    else {
      this[0x14] = (NetControllerLocal)0x0;
      *(undefined4 *)(this + 0x28) = 0;
    }
    pNVar8 = *(NetAvatar **)(this + 8);
    if (*(float *)(pNVar8 + 0x1b90) + *(float *)(pNVar8 + 0x1b9c) * -0.5 != 0.0) {
      NetAvatar::UpdatePunchedTile(pNVar8);
    }
  }
  if (lVar2 == local_48) {
    return;
  }
  __stack_chk_fail();
}