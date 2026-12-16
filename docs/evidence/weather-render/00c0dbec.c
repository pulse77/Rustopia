/* WARNING: Removing unreachable block (ram,0x00c0dc8c) */
/* Background_Surgery::Init(bool) */

void __thiscall Background_Surgery::Init(Background_Surgery *this,bool param_1)

{
  GameLogicComponent *this_00;
  long lVar1;
  int iVar2;
  int iVar3;
  undefined8 local_38;
  undefined8 uStack_30;

  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar1 = GameLogicComponent::GetTileMap(this_00);
    iVar2 = *(int *)(lVar1 + 8);
    iVar3 = *(int *)(lVar1 + 0xc);
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
                    /* try { // try from 00c0dc30 to 00d0dc9b has its CatchHandler @ 00c0dc30
                       catch() { ... } // from try @ 00c0dc30 with catch @ 00c0dc30
                       catch() { ... } // from try @ 00c0dca0 with catch @ 00c0dc30
                       catch() { ... } // from try @ 00c0de14 with catch @ 00c0dc30 */
    *(float *)(this + 0x38) = (float)iVar2 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar3 * 32.0;
  }
  else {
    GetScreenRect();
    *(undefined8 *)(this + 0x38) = uStack_30;
    *(undefined8 *)(this + 0x30) = local_38;
  }
  Background_Clouds::InitClouds(*(Background_Clouds **)(this + 0xa8),10);
  Background_Clouds::InitClouds(*(Background_Clouds **)(this + 0xb0),10);
  return;
}
