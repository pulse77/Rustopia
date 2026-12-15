/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Party::Init(bool) */

void __thiscall Background_Party::Init(Background_Party *this,bool param_1)

{
  uint *puVar1;
  float *pfVar2;
  long lVar3;
  undefined4 uVar4;
  int iVar5;
  int iVar6;
  GameLogicComponent *this_00;
  long lVar7;
  int iVar8;
  int iVar9;
  float fVar10;
  float fVar11;
  float local_70;
  uint local_6c;
  long local_68;

  lVar3 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b20004 with catch @ 00b20e40 */
  local_68 = ___stack_chk_guard;
  if (param_1) {
    *(undefined8 *)(this + 0x110) = *(undefined8 *)(this + 0x108);
    *(undefined8 *)(this + 0x128) = *(undefined8 *)(this + 0x120);
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar7 = GameLogicComponent::GetTileMap(this_00);
                    /* catch() { ... } // from try @ 00b1fddc with catch @ 00b20e78 */
    iVar8 = *(int *)(lVar7 + 8);
    iVar9 = *(int *)(lVar7 + 0xc);
                    /* catch() { ... } // from try @ 00b1fdf0 with catch @ 00b20e80 */
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
    *(float *)(this + 0x38) = (float)iVar8 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar9 * 32.0;
    lVar7 = GetCamera();
    fVar10 = *(float *)(lVar7 + 0x30);
    if (fVar10 != 0.0) {
      fVar11 = *(float *)(lVar7 + 0x34);
                    /* catch() { ... } // from try @ 00b1ffec with catch @ 00b20eb8 */
      uVar4 = RandomRange(5,0xd);
                    /* catch() { ... } // from try @ 00b20028 with catch @ 00b20ec0 */
                    /* catch() { ... } // from try @ 00b2003c with catch @ 00b20ec8 */
      *(undefined4 *)(this + 0x9c) = uVar4;
                    /* catch() { ... } // from try @ 00b20060 with catch @ 00b20ed0 */
      uVar4 = RandomRangeFloat(20.0,60.0);
      iVar9 = *(int *)(this + 0x9c);
                    /* catch() { ... } // from try @ 00b20080 with catch @ 00b20ed8 */
      *(undefined4 *)(this + 0xa0) = uVar4;
                    /* catch() { ... } // from try @ 00b200b4 with catch @ 00b20ee0 */
                    /* catch() { ... } // from try @ 00b200e0 with catch @ 00b20ee8 */
      iVar8 = (int)(fVar10 / (float)iVar9) + 2;
                    /* catch() { ... } // from try @ 00b20100 with catch @ 00b20ef0 */
      *(int *)(this + 0x100) = iVar8;
                    /* catch() { ... } // from try @ 00b20124 with catch @ 00b20ef8 */
      *(int *)(this + 0x104) = iVar8;
                    /* catch() { ... } // from try @ 00b2013c with catch @ 00b20f00 */
      iVar8 = (int)(fVar11 / (float)iVar8) + 1;
      *(int *)(this + 0xf8) = iVar9;
      *(int *)(this + 0xfc) = iVar8;
      if (0 < iVar8 * iVar9) {
        iVar8 = 0;
        do {
          iVar9 = RandomRange(0x40,0xff);
          iVar5 = RandomRange(0x40,0xff);
          iVar6 = RandomRange(0x40,0xff);
          local_6c = iVar5 * 0x10000 + iVar9 * 0x100 + iVar6 * 0x1000000;
          puVar1 = *(uint **)(this + 0x110);
          if (puVar1 == *(uint **)(this + 0x118)) {
            std::vector<unsigned_int,std::allocator<unsigned_int>>::
            _M_emplace_back_aux<unsigned_int>
                      ((vector<unsigned_int,std::allocator<unsigned_int>> *)(this + 0x108),&local_6c
                      );
          }
          else {
            *puVar1 = local_6c;
            *(uint **)(this + 0x110) = puVar1 + 1;
          }
          local_70 = (float)RandomRangeFloat(0.0,1.0);
          pfVar2 = *(float **)(this + 0x128);
          if (pfVar2 == *(float **)(this + 0x130)) {
                    /* catch() { ... } // from try @ 00b20220 with catch @ 00b20fb8 */
            std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>
                      ((vector<float,std::allocator<float>> *)(this + 0x120),&local_70);
          }
          else {
            *pfVar2 = local_70;
            *(float **)(this + 0x128) = pfVar2 + 1;
          }
                    /* catch() { ... } // from try @ 00b2022c with catch @ 00b20fc0 */
          iVar8 = iVar8 + 1;
                    /* catch() { ... } // from try @ 00b20240 with catch @ 00b20fc8 */
        } while (iVar8 < *(int *)(this + 0xfc) * *(int *)(this + 0xf8));
      }
                    /* catch() { ... } // from try @ 00b20254 with catch @ 00b20fd0 */
                    /* catch() { ... } // from try @ 00b20268 with catch @ 00b20fd8 */
      *(undefined4 *)(this + 0xc0) = 0x3f000000;
      *(undefined8 *)(this + 0xb8) = 0;
                    /* catch() { ... } // from try @ 00b2027c with catch @ 00b20fe0 */
      PickPattern(this);
                    /* catch() { ... } // from try @ 00b20290 with catch @ 00b20fe8 */
                    /* catch() { ... } // from try @ 00b202a8 with catch @ 00b20ff0 */
      uVar4 = RandomRangeFloat(0.0,1.0);
      *(undefined4 *)(this + 0xe0) = uVar4;
      uVar4 = RandomRangeFloat(0.0,1.0);
      *(undefined4 *)(this + 0xe4) = uVar4;
      uVar4 = RandomRangeFloat(0.0,1.0);
      *(undefined4 *)(this + 0xe8) = uVar4;
      uVar4 = RandomRangeFloat(0.0,1.0);
      *(undefined4 *)(this + 0xec) = uVar4;
      uVar4 = RandomRangeFloat(0.0,1.0);
      *(undefined4 *)(this + 0xf0) = uVar4;
      uVar4 = RandomRangeFloat(0.0,1.0);
      *(undefined4 *)(this + 0xf4) = uVar4;
    }
  }
  if (lVar3 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
