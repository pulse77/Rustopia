/* GameLogicComponent::OnSetBaseWeather(VariantList*) */

void __thiscall GameLogicComponent::OnSetBaseWeather(GameLogicComponent *this,VariantList *param_1)

{
  undefined4 uVar1;
  int iVar2;
  int iVar3;
  World *pWVar4;

                    /* try { // try from 0097e798 to 00a7e813 has its CatchHandler @ 0097e798
                       catch() { ... } // from try @ 0097e798 with catch @ 0097e798
                       catch() { ... } // from try @ 0097e844 with catch @ 0097e798 */
  pWVar4 = *(World **)(this + 0xe8);
  if ((pWVar4 == (World *)0x0) || (*(long *)(this + 0xf0) == 0)) {
    LogMsg("Can\'t set base weather, no map loaded");
    return;
  }
  if (*(int *)param_1 == 0) {
    *(undefined4 *)param_1 = 5;
    *(undefined4 *)(param_1 + 0x10) = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(param_1 + 0x28) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(param_1 + 0x28),param_1);
      pWVar4 = *(World **)(this + 0xe8);
    }
  }
  uVar1 = *(undefined4 *)(param_1 + 0x10);
  iVar2 = World::GetActiveWeatherType(pWVar4);
  pWVar4 = *(World **)(this + 0xe8);
  *(short *)(pWVar4 + 0x74) = (short)uVar1;
                    /* try { // try from 0097e814 to 00a7e843 has its CatchHandler @ 0097e8cc */
  iVar3 = World::GetActiveWeatherType(pWVar4);
  if (iVar2 != iVar3) {
    WorldRenderer::InitWeather(*(WorldRenderer **)(this + 0xf0));
    return;
  }
  return;
}
