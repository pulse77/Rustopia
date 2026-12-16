/* TouchHandlerArcadeComponent::HandleClickStartSecond(CL_Vec2<float>&, unsigned int) */
void __thiscall
TouchHandlerArcadeComponent::HandleClickStartSecond
          (TouchHandlerArcadeComponent *this,CL_Vec2 *param_1,uint param_2)
{
  undefined4 uVar1;
  BaseApp *pBVar2;
  long lVar3;
  float fVar4;
  if (*(int *)(this + 0xe4) == -1) {
    fVar4 = *(float *)param_1;
    if (((*(float *)(this + 0xd0) <= fVar4) && (fVar4 <= *(float *)(this + 0xd8))) ||
       ((fVar4 <= *(float *)(this + 0xd0) && (*(float *)(this + 0xd8) <= fVar4)))) {
      fVar4 = *(float *)(param_1 + 4);
                    /* try { // try from 00905444 to 00a0544b has its CatchHandler @ 009056a0 */
                    /* try { // try from 0090544c to 00a0545f has its CatchHandler @ 009056a8 */
                    /* try { // try from 00905460 to 00a0546b has its CatchHandler @ 009056e8 */
      if (((*(float *)(this + 0xd4) <= fVar4) && (fVar4 <= *(float *)(this + 0xdc))) ||
         ((fVar4 <= *(float *)(this + 0xd4) && (*(float *)(this + 0xdc) <= fVar4)))) {
        pBVar2 = (BaseApp *)GetBaseApp();
        lVar3 = BaseApp::GetTouch(pBVar2,param_2);
        *(uint *)(this + 0xe4) = param_2;
        uVar1 = *(undefined4 *)(lVar3 + 8);
        *(undefined4 *)(this + 0xf0) = *(undefined4 *)(lVar3 + 4);
        *(undefined4 *)(this + 0xf4) = uVar1;
        pBVar2 = (BaseApp *)GetBaseApp();
                    /* try { // try from 00905490 to 00a0549b has its CatchHandler @ 009056f0 */
        lVar3 = BaseApp::GetTouch(pBVar2,*(int *)(this + 0xe0));
        uVar1 = *(undefined4 *)(lVar3 + 8);
        *(undefined4 *)(this + 0xe8) = *(undefined4 *)(lVar3 + 4);
        *(undefined4 *)(this + 0xec) = uVar1;
      }
    }
                    /* try { // try from 0090549c to 00a054bb has its CatchHandler @ 00905170 */
    return;
  }
  LogMsg("Ignoring finger, already tracking two");
  return;
}