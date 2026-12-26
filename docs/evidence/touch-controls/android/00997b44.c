/* LevelTouchComponent::OnOverMove(VariantList*) */
void __thiscall LevelTouchComponent::OnOverMove(LevelTouchComponent *this,VariantList *param_1)
{
  undefined4 uVar1;
  GameLogicComponent *this_00;
  long lVar2;
  BaseApp *this_01;
  this_00 = (GameLogicComponent *)GetGameLogic();
  lVar2 = GameLogicComponent::GetLocalPlayer(this_00);
  if (lVar2 == 0) {
                    /* try { // try from 00997b88 to 00a97b9f has its CatchHandler @ 00998198 */
    LogMsg("Can\'t touch yet");
    return;
  }
  this_01 = (BaseApp *)GetBaseApp();
  if (*(int *)(param_1 + 0x60) == 0) {
    *(undefined4 *)(param_1 + 0x60) = 5;
    *(undefined4 *)(param_1 + 0x70) = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(param_1 + 0x88) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
                    /* try { // try from 00997bb0 to 00a97bc3 has its CatchHandler @ 009981a0 */
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(param_1 + 0x88),param_1 + 0x60);
    }
  }
  lVar2 = BaseApp::GetTouch(this_01,*(int *)(param_1 + 0x70));
  uVar1 = *(undefined4 *)(lVar2 + 8);
  *(undefined4 *)(this + 0xac) = *(undefined4 *)(lVar2 + 4);
  *(undefined4 *)(this + 0xb0) = uVar1;
                    /* try { // try from 00997bd0 to 00a97bdb has its CatchHandler @ 009981a8 */
  return;
}