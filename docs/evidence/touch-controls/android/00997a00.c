/* LevelTouchComponent::OnUpdate(VariantList*) */
void LevelTouchComponent::OnUpdate(VariantList *param_1)
{
  long lVar1;
  undefined4 uVar2;
  int iVar3;
  LevelTouchComponent *pLVar4;
  BaseApp *pBVar5;
  GameLogicComponent *this;
  long lVar6;
  undefined8 uVar7;
  ushort uVar8;
  undefined4 local_38;
  undefined4 local_34;
  undefined1 auStack_30 [8];
  long local_28;
  lVar1 = ___stack_chk_guard;
                    /* try { // try from 00997a04 to 00a97a17 has its CatchHandler @ 009980e4 */
  local_28 = ___stack_chk_guard;
                    /* try { // try from 00997a24 to 00a97a2f has its CatchHandler @ 009980ec */
  if ((*(ushort *)(param_1 + 0xbc) & 0xff) == 0) {
    uVar8 = *(ushort *)(param_1 + 0xbc) >> 8;
  }
  else {
    pLVar4 = (LevelTouchComponent *)GetBaseApp();
    ModZoom(pLVar4,*(float *)(pLVar4 + 0x30c) * 0.05,false);
    uVar8 = (ushort)(byte)param_1[0xbd];
  }
  if (uVar8 != 0) {
    pLVar4 = (LevelTouchComponent *)GetBaseApp();
                    /* try { // try from 00997a60 to 00a97a87 has its CatchHandler @ 00997fd8 */
    ModZoom(pLVar4,*(float *)(pLVar4 + 0x30c) * 0.05,true);
  }
  g_bIsTouchingTooFarAway = 0;
                    /* try { // try from 00997a88 to 00a97a9b has its CatchHandler @ 00998144 */
  if (param_1[0xa8] != (VariantList)0x0) {
    if (*(int *)(param_1 + 0xb8) == 0) {
      pBVar5 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar5);
      uVar2 = GetTick();
      *(undefined4 *)(param_1 + 0xb8) = uVar2;
    }
    this = (GameLogicComponent *)GetGameLogic();
    lVar6 = GameLogicComponent::GetLocalPlayer(this);
                    /* try { // try from 00997aac to 00a97ab7 has its CatchHandler @ 0099814c */
    if (lVar6 == 0) {
                    /* try { // try from 00997ae4 to 00a97b0b has its CatchHandler @ 00997fd8 */
      LogMsg("Can\'t touch yet");
      param_1[0xa8] = (VariantList)0x0;
      goto LAB_00997b20;
    }
    pBVar5 = (BaseApp *)GetBaseApp();
    BaseApp::GetActiveTimingSystem(pBVar5);
    iVar3 = GetTick();
    if ((uint)(iVar3 - *(int *)(param_1 + 0xb8)) >> 3 < 0x55f) {
      uVar7 = GetCamera();
      local_38 = *(undefined4 *)(param_1 + 0xac);
      local_34 = *(undefined4 *)(param_1 + 0xb0);
                    /* try { // try from 00997b0c to 00a97b27 has its CatchHandler @ 00997fe8 */
      WorldCamera::ScreenToWorld(auStack_30,uVar7,&local_38);
      HandleTouchAtWorldCoordinates((LevelTouchComponent *)param_1,auStack_30,0);
      goto LAB_00997b20;
    }
    param_1[0xa8] = (VariantList)0x0;
  }
  *(undefined4 *)(param_1 + 0xb8) = 0;
LAB_00997b20:
  if (lVar1 == local_28) {
    return;
  }
  __stack_chk_fail();
}