/* Background_Blank::Init(bool) */

void __thiscall Background_Blank::Init(Background_Blank *this,bool param_1)

{
  GameLogicComponent *this_00;
  long lVar1;
  int iVar2;
  int iVar3;

  if (param_1) {
                    /* catch() { ... } // from try @ 00b04b8c with catch @ 00b05420 */
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar1 = GameLogicComponent::GetTileMap(this_00);
                    /* catch() { ... } // from try @ 00b04c1c with catch @ 00b05428 */
    iVar2 = *(int *)(lVar1 + 8);
    iVar3 = *(int *)(lVar1 + 0xc);
                    /* catch() { ... } // from try @ 00b04c30 with catch @ 00b05430 */
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar2 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar3 * 32.0;
  }
  return;
}
