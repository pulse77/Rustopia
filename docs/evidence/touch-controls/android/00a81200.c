/* NetControllerLocal::OnArcadeInput(int, bool) */
void __thiscall NetControllerLocal::OnArcadeInput(NetControllerLocal *this,int param_1,bool param_2)
{
  undefined4 uVar1;
  GameLogicComponent *pGVar2;
  long lVar3;
  ulong uVar4;
  BaseApp *pBVar5;
  ArcadeInputComponent *pAVar6;
  char *pcVar7;
  pGVar2 = (GameLogicComponent *)GetGameLogic();
  lVar3 = GameLogicComponent::GetLocalPlayer(pGVar2);
  if (lVar3 != 0) {
    pGVar2 = (GameLogicComponent *)GetGameLogic();
    lVar3 = GameLogicComponent::GetLocalPlayer(pGVar2);
    if (-1 < *(int *)(lVar3 + 0x1b44)) {
      return;
    }
  }
  pGVar2 = (GameLogicComponent *)GetGameLogic();
  lVar3 = GameLogicComponent::GetLocalPlayer(pGVar2);
  if (lVar3 != 0) {
    GetGameLogic();
    uVar4 = GameLogicComponent::DialogIsOpened();
    if ((uVar4 & 1) != 0) {
      (**(code **)(*(long *)this + 0x28))(this);
      return;
    }
  }
  switch(param_1) {
  case 0x7a124:
    NetAvatar::SetJumpKeyState(*(NetAvatar **)(this + 8),param_2);
    if (param_2) {
      pBVar5 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar5);
      uVar1 = GetTick();
      *(undefined4 *)(this + 0x20) = uVar1;
                    /* try { // try from 00a812b4 to 00b8141b has its CatchHandler @ 00a812b4
    }
    else {
      *(undefined4 *)(this + 0x20) = 0;
    }
    break;
  case 0x7a125:
    NetAvatar::SetDownKeyState(*(NetAvatar **)(this + 8),param_2);
    if (param_2) {
      pBVar5 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar5);
      uVar1 = GetTick();
      *(undefined4 *)(this + 0x24) = uVar1;
    }
    else {
      *(undefined4 *)(this + 0x24) = 0;
    }
    break;
  case 0x7a126:
    pAVar6 = (ArcadeInputComponent *)GetArcadeComponent();
    ArcadeInputComponent::SetDirectionKey(pAVar6,0,param_2,0);
    uVar1 = 0;
    if (param_2) {
      pBVar5 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar5);
      uVar1 = GetTick();
    }
    *(undefined4 *)(this + 0x18) = uVar1;
    break;
  case 0x7a127:
    pAVar6 = (ArcadeInputComponent *)GetArcadeComponent();
    ArcadeInputComponent::SetDirectionKey(pAVar6,1,param_2,0);
    uVar1 = 0;
    if (param_2) {
      pBVar5 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar5);
      uVar1 = GetTick();
    }
    *(undefined4 *)(this + 0x1c) = uVar1;
    break;
  case 0x7a128:
  case 0x7a129:
  case 0x7a12a:
  case 0x7a12b:
  case 0x7a12c:
  case 0x7a12d:
    break;
  case 0x7a12e:
    this[0x14] = (NetControllerLocal)param_2;
    if (param_2) {
      pBVar5 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(pBVar5);
      uVar1 = GetTick();
    }
    else {
      uVar1 = 0;
    }
    *(undefined4 *)(this + 0x28) = uVar1;
    break;
  case 0x7a12f:
    if (param_2) {
      pcVar7 = "Pushed action button";
    }
    else {
      pcVar7 = "Released action button";
    }
    LogMsg(pcVar7);
    return;
  default:
    if (param_1 == 0x7a158) {
      NetAvatar::SetJumpKeyState(*(NetAvatar **)(this + 8),param_2);
      if (param_2) {
        pBVar5 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(pBVar5);
        uVar1 = GetTick();
        *(undefined4 *)(this + 0x2c) = uVar1;
      }
      else {
        *(undefined4 *)(this + 0x2c) = 0;
      }
    }
  }
  return;
}