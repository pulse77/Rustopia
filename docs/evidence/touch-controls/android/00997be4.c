/* LevelTouchComponent::OnTouchEnd(VariantList*) */
void LevelTouchComponent::OnTouchEnd(VariantList *param_1)
{
  GameLogicComponent *pGVar1;
  long lVar2;
  pGVar1 = (GameLogicComponent *)GetGameLogic();
  lVar2 = GameLogicComponent::GetLocalPlayer(pGVar1);
  if (lVar2 != 0) {
    pGVar1 = (GameLogicComponent *)GetGameLogic();
    lVar2 = GameLogicComponent::GetLocalPlayer(pGVar1);
                    /* try { // try from 00997c0c to 00a97c1f has its CatchHandler @ 00997fd8 */
    if (*(float *)(lVar2 + 0x1b80) + *(float *)(lVar2 + 0x1b8c) * -0.5 != 0.0) {
      pGVar1 = (GameLogicComponent *)GetGameLogic();
                    /* try { // try from 00997c20 to 00a984f7 has its CatchHandler @ 009978c0 */
      lVar2 = GameLogicComponent::GetLocalPlayer(pGVar1);
      *(float *)(lVar2 + 0x1b80) = *(float *)(lVar2 + 0x1b8c) * 0.5 + 0.0;
      *(float *)(lVar2 + 0x1b88) = *(float *)(lVar2 + 0x1b8c) + 0.0;
    }
    return;
  }
  LogMsg("Can\'t touch yet");
  return;
}