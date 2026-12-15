/* WARNING: Removing unreachable block (ram,0x00bfee90) */
/* WARNING: Removing unreachable block (ram,0x00bfeeb0) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Mascot::Init(bool) */

void __thiscall Background_Mascot::Init(Background_Mascot *this,bool param_1)

{
  RenderObject *pRVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  GameLogicComponent *this_00;
  long lVar5;
  SurfaceAnim *this_01;
  undefined8 uVar6;
  undefined4 *puVar7;
  int *piVar8;
  code *pcVar9;
  RenderObject *pRVar10;
  RenderObject *pRVar11;
  int iVar12;
  int iVar13;
  Background_Mascot *pBVar15;
  float fVar14;
  undefined4 local_148;
  undefined4 uStack_144;
  undefined8 local_140;
  undefined4 local_138;
  undefined4 uStack_134;
  undefined8 local_130;
  float local_128;
  float local_120;
  undefined1 auStack_118 [8];
  long local_110;
  long local_108;
  undefined8 local_100;
  undefined8 uStack_f8;
  undefined8 local_f0;
  undefined8 uStack_e8;
  undefined4 local_d8;
  undefined4 local_d4;
  undefined8 local_d0;
  undefined8 uStack_c8;
  undefined5 uStack_c0;
  undefined3 uStack_bb;
  float fStack_b8;
  undefined1 uStack_b4;
  long local_a8;

  lVar4 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00bfe540 with catch @ 00bfea4c */
                    /* catch() { ... } // from try @ 00bfe554 with catch @ 00bfea54 */
                    /* catch() { ... } // from try @ 00bfe568 with catch @ 00bfea5c */
  local_a8 = ___stack_chk_guard;
  *(undefined4 *)(this + 0x278) = 0;
  *(undefined8 *)(this + 0x28c) = 0;
  if (param_1) {
    this_00 = (GameLogicComponent *)GetGameLogic();
    lVar5 = GameLogicComponent::GetTileMap(this_00);
                    /* catch() { ... } // from try @ 00bfe5a4 with catch @ 00bfeaa4 */
    iVar12 = *(int *)(lVar5 + 8);
    iVar13 = *(int *)(lVar5 + 0xc);
                    /* catch() { ... } // from try @ 00bfe5b8 with catch @ 00bfeaac */
    *(undefined4 *)(this + 0x30) = 0;
    *(undefined4 *)(this + 0x34) = 0;
                    /* catch() { ... } // from try @ 00bfe5c8 with catch @ 00bfeab4 */
    *(float *)(this + 0x38) = (float)iVar12 * 32.0;
    *(float *)(this + 0x3c) = (float)iVar13 * 32.0;
  }
  pcVar9 = *(code **)(*(long *)this + 0x30);
  lVar5 = GetCamera();
  local_d8 = *(undefined4 *)(lVar5 + 0x20);
  local_d4 = *(undefined4 *)(lVar5 + 0x24);
  (*pcVar9)(this,&local_d8);
  GetCamera();
  WorldCamera::GetViewableWorldRect();
  iVar12 = 0;
  *(undefined8 *)(this + 0x2b8) = *(undefined8 *)(this + 0x2b0);
  do {
    local_d0 = 0;
    uStack_f8 = uStack_e8;
    local_100 = local_f0;
                    /* WARNING: Load size is inaccurate */
    BkgdPineapple::Init(*(BkgdPineapple **)(this + 0x288),&local_d0,&local_100,0xffffffff);
    fStack_b8 = ((float)iVar12 / 100.0) * 1.4 + 0.1;
    puVar7 = *(undefined4 **)(this + 0x2b8);
    if (puVar7 == *(undefined4 **)(this + 0x2c0)) {
      std::vector<BkgdUnFlip,std::allocator<BkgdUnFlip>>::_M_emplace_back_aux<BkgdUnFlip_const&>
                ((vector<BkgdUnFlip,std::allocator<BkgdUnFlip>> *)(this + 0x2b0),
                 (BkgdUnFlip *)&local_d0);
    }
    else {
      *puVar7 = (undefined4)local_d0;
      puVar7[1] = local_d0._4_4_;
      *(ulong *)((long)puVar7 + 0x15) = CONCAT17(uStack_b4,CONCAT43(fStack_b8,uStack_bb));
      *(ulong *)(puVar7 + 4) = CONCAT35(uStack_bb,uStack_c0);
      *(undefined8 *)(puVar7 + 2) = uStack_c8;
      *(long *)(this + 0x2b8) = *(long *)(this + 0x2b8) + 0x20;
    }
    iVar12 = iVar12 + 1;
  } while (iVar12 != 100);
  this_01 = operator_new(0x70);
  SurfaceAnim::SurfaceAnim(this_01);
  *(SurfaceAnim **)(this + 0x2c8) = this_01;
  *(undefined4 *)(this_01 + 0x38) = 0;
  uVar6 = GetApp();
  FUN_010edbf8(&local_110,"game/particles.rttex",auStack_118);
  App::GetSmartFileName(&local_108,uVar6,&local_110);
  Surface::LoadFile((Surface *)this_01,&local_108,0);
  if ((undefined8 *)(local_108 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_108 + -8);
    do {
      iVar12 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar12 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar12 < 1) {
      operator_delete((undefined8 *)(local_108 + -0x18));
    }
  }
  if ((undefined8 *)(local_110 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_110 + -8);
    do {
      iVar12 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar12 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar12 < 1) {
      operator_delete((undefined8 *)(local_110 + -0x18));
    }
  }
  uStack_c8 = 0xb00000006;
  local_d0 = 0x100000004;
  pRVar11 = *(RenderObject **)(this + 0x228);
  pRVar10 = *(RenderObject **)(this + 0x220);
  for (pRVar1 = pRVar10; pRVar11 != pRVar1; pRVar1 = pRVar1 + 0x428) {
    Background_Customizable::RenderObject::~RenderObject(pRVar1);
  }
  *(RenderObject **)(this + 0x228) = pRVar10;
  GetScreenRect();
  iVar12 = 0;
  pBVar15._0_4_ = (Background_Mascot *)((local_120 - local_128) * 0.0009765625 * 4.0);
  do {
    iVar13 = Random(0x44c);
    fVar14 = (float)iVar13;
    local_130 = 0x1000000010;
    iVar13 = Random(2);
    local_138 = *(undefined4 *)(&local_d0 + iVar13);
    uStack_134 = *(undefined4 *)((long)&local_d0 + (long)iVar13 * 8 + 4);
    AddShamrock(pBVar15._0_4_,fVar14,
                ((fVar14 / 1100.0) * (1100.0 - fVar14) * 0.25 + 1.0) * 0.5 + 32.0,this,iVar12,1,0x20
                ,this + 0x2c8,0,0,&local_130,&local_138);
    iVar12 = iVar12 + 1;
  } while (iVar12 != 0x10);
  pRVar11 = *(RenderObject **)(this + 600);
  pRVar10 = *(RenderObject **)(this + 0x250);
  for (pRVar1 = pRVar10; pRVar11 != pRVar1; pRVar1 = pRVar1 + 0x428) {
    Background_Customizable::RenderObject::~RenderObject(pRVar1);
  }
  iVar12 = 0;
  *(RenderObject **)(this + 600) = pRVar10;
  do {
    iVar13 = Random(0x44c);
    fVar14 = (float)iVar13;
    local_140 = 0x1000000010;
    iVar13 = Random(2);
    local_148 = *(undefined4 *)(&local_d0 + iVar13);
    uStack_144 = *(undefined4 *)((long)&local_d0 + (long)iVar13 * 8 + 4);
    AddShamrock(pBVar15._0_4_,fVar14,
                ((fVar14 / 1100.0) * (1100.0 - fVar14) * 0.25 + 1.0) * 0.5 + 32.0,this,iVar12,0,0x20
                ,this + 0x2c8,0,0,&local_140,&local_148);
    iVar12 = iVar12 + 1;
  } while (iVar12 != 8);
  Background_Customizable::Init(SUB81(this,0));
  if (lVar4 != local_a8) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
