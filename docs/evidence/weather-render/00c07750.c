/* WARNING: Removing unreachable block (ram,0x00c0796c) */
/* WARNING: Removing unreachable block (ram,0x00c0798c) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_FloatingIslands::Init(bool) */

void Background_FloatingIslands::Init(bool param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  Background_Customizable *this;
  float *pfVar5;
  int *piVar6;
  code *pcVar7;
  float fVar8;
  float local_ac [2];
  float local_a4;
  float local_9c;
  undefined4 local_98;
  float local_94;
  undefined1 auStack_90 [8];
  long local_88;
  undefined1 auStack_80 [8];
  long local_78;
  float local_70;
  float local_68;
  long local_58;

  lVar4 = ___stack_chk_guard;
  this = (Background_Customizable *)(ulong)param_1;
  local_58 = ___stack_chk_guard;
  Background_Customizable::SetBackColor(this,0xf28224ff);
  GetScreenRect();
                    /* catch() { ... } // from try @ 00c06dc8 with catch @ 00c07798 */
                    /* catch() { ... } // from try @ 00c06ddc with catch @ 00c077a0 */
  pcVar7 = *(code **)(*(long *)this + 0x48);
                    /* catch() { ... } // from try @ 00c06dec with catch @ 00c077a8 */
  FUN_010edbf8(&local_78,"game/float_skybg.rttex",auStack_80);
  fVar8 = (local_68 - local_70) * 0.0009765625;
  (*pcVar7)(fVar8,0x3f800000,this,0,&local_78);
                    /* catch() { ... } // from try @ 00c06e28 with catch @ 00c077f0 */
                    /* catch() { ... } // from try @ 00c06e3c with catch @ 00c077f8 */
  if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
    piVar6 = (int *)(local_78 + -8);
    do {
      iVar1 = *piVar6;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_78 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 00c06e50 with catch @ 00c07800 */
  fVar8 = fVar8 * (float)0x3f666666;
  SetupTopLeftIsland((Background_FloatingIslands *)this,fVar8);
  SetupBottomLeftIsland((Background_FloatingIslands *)this,fVar8);
  SetupCenterIsland((Background_FloatingIslands *)this,fVar8);
  SetupBottomRightIsland((Background_FloatingIslands *)this,fVar8);
  pcVar7 = *(code **)(*(long *)this + 0x40);
                    /* catch() { ... } // from try @ 00c06e88 with catch @ 00c07848 */
                    /* catch() { ... } // from try @ 00c06e9c with catch @ 00c07850 */
  FUN_010edbf8(&local_88,"game/float_clouds12.rttex",auStack_90);
                    /* catch() { ... } // from try @ 00c06eb0 with catch @ 00c07858 */
  GetScreenRect();
  local_98 = 0;
  local_94 = (local_9c - local_a4) * 1.1;
                    /* catch() { ... } // from try @ 00c06f34 with catch @ 00c078a0 */
  (*pcVar7)(fVar8,0x40a00000,this,10000,0x10,&local_88,0xffffffff,&local_98,0);
                    /* catch() { ... } // from try @ 00c06f48 with catch @ 00c078a8 */
                    /* catch() { ... } // from try @ 00c06f58 with catch @ 00c078b0 */
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 00c06ff4 with catch @ 00c07950 */
    piVar6 = (int *)(local_88 + -8);
    do {
                    /* catch() { ... } // from try @ 00c07008 with catch @ 00c07958 */
      iVar1 = *piVar6;
                    /* catch() { ... } // from try @ 00c0701c with catch @ 00c07960 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar6,0x10);
      if (bVar3) {
        *piVar6 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_88 + -0x18));
                    /* catch() { ... } // from try @ 00c07090 with catch @ 00c079a8 */
    }
  }
  local_ac[0] = (float)RandomRangeFloat(0.0,6.2831855);
  pfVar5 = *(float **)(this + 0x278);
  if (pfVar5 == *(float **)(this + 0x280)) {
    std::vector<float,std::allocator<float>>::_M_emplace_back_aux<float>
              ((vector<float,std::allocator<float>> *)(this + 0x270),local_ac);
  }
  else {
    *pfVar5 = local_ac[0];
    *(float **)(this + 0x278) = pfVar5 + 1;
  }
                    /* catch() { ... } // from try @ 00c06f94 with catch @ 00c078f8 */
  Background_Customizable::Init(param_1);
                    /* catch() { ... } // from try @ 00c06fa8 with catch @ 00c07900 */
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* catch() { ... } // from try @ 00c06fbc with catch @ 00c07908 */
  return;
}
