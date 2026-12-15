/* Background_Sunset::Init(bool) */

void __thiscall Background_Sunset::Init(Background_Sunset *this,bool param_1)

{
  GameLogicComponent *this_00;
  long lVar1;
  int iVar2;
  int iVar3;

  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar1 = GameLogicComponent::GetTileMap(this_00);
    iVar2 = *(int *)(lVar1 + 8);
    iVar3 = *(int *)(lVar1 + 0xc);
                    /* try { // try from 00afb498 to 00bfb4ab has its CatchHandler @ 00afd64c */
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar2 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar3 * 32.0;
    Background_Clouds::InitClouds(*(Background_Clouds **)(this + 0xa0),0x1e);
    return;
  }
  return;
}
