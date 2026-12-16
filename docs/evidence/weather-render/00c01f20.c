
/* WARNING: Removing unreachable block (ram,0x00c0257c) */
/* WARNING: Removing unreachable block (ram,0x00c021b8) */
/* WARNING: Removing unreachable block (ram,0x00c02448) */
/* WARNING: Removing unreachable block (ram,0x00c022b8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* DigitalRainString::Init(CL_Rectf, int) */

void __thiscall DigitalRainString::Init(DigitalRainString *this,float *param_2,uint param_3)

{
  long *plVar1;
  int iVar2;
  char cVar3;
  bool bVar4;
  long lVar5;
  long lVar6;
  int iVar7;
  undefined4 uVar8;
  int *piVar9;
  undefined8 *puVar10;
  int iVar11;
  ulong uVar12;
  long lVar13;
  vector<std::string,std::allocator<std::string>> *this_00;
  long *plVar14;
  DigitalRainString *pDVar15;
  long *plVar16;
  ulong uVar17;
  ulong uVar18;
  float fVar19;
  float fVar20;
  undefined1 auStack_a8 [8];
  long local_a0;
  undefined1 *local_98;
  undefined1 auStack_90 [8];
  int local_88;
  undefined4 uStack_84;
  undefined1 local_78;
  undefined1 local_77;
  long local_70 [2];
  
  lVar6 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00c018d4 with catch @ 00c01f28 */
                    /* catch() { ... } // from try @ 00c018e8 with catch @ 00c01f30 */
                    /* catch() { ... } // from try @ 00c018f8 with catch @ 00c01f38 */
  local_70[1] = ___stack_chk_guard;
  pDVar15 = this + 0x10;
  iVar11 = *(int *)pDVar15;
  if (iVar11 != -1) {
    lVar5 = 0x15f9f60;
    for (lVar13 = g_PositionSet._16_8_; lVar13 != 0; lVar13 = *(long *)(lVar13 + 0x10)) {
                    /* catch() { ... } // from try @ 00c019a4 with catch @ 00c01f88 */
                    /* catch() { ... } // from try @ 00c019b4 with catch @ 00c01f90 */
      while (*(int *)(lVar13 + 0x20) < iVar11) {
        lVar13 = *(long *)(lVar13 + 0x18);
        if (lVar13 == 0) goto LAB_00c01fbc;
      }
      lVar5 = lVar13;
    }
LAB_00c01fbc:
    if ((lVar5 != 0x15f9f60) && (*(int *)(lVar5 + 0x20) <= iVar11)) {
                    /* catch() { ... } // from try @ 00c019f0 with catch @ 00c01fd8 */
                    /* catch() { ... } // from try @ 00c01a04 with catch @ 00c01fe0 */
      piVar9 = (int *)std::map<int,int,std::less<int>,std::allocator<std::pair<int_const,int>>>::
                      operator[]((map<int,int,std::less<int>,std::allocator<std::pair<int_const,int>>>
                                  *)g_PositionSet,(int *)pDVar15);
                    /* catch() { ... } // from try @ 00c01a18 with catch @ 00c01fe8 */
      *piVar9 = *piVar9 + -1;
      piVar9 = (int *)std::map<int,int,std::less<int>,std::allocator<std::pair<int_const,int>>>::
                      operator[]((map<int,int,std::less<int>,std::allocator<std::pair<int_const,int>>>
                                  *)g_PositionSet,(int *)pDVar15);
      if (*piVar9 < 1) {
        std::
        _Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
        ::erase((_Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
                 *)g_PositionSet,(int *)pDVar15);
      }
    }
  }
  *(undefined4 *)pDVar15 = 0xffffffff;
  fVar20 = param_2[2] - *param_2;
                    /* catch() { ... } // from try @ 00c01a50 with catch @ 00c02030 */
  if (fVar20 != 0.0) {
                    /* catch() { ... } // from try @ 00c01a64 with catch @ 00c02038 */
                    /* catch() { ... } // from try @ 00c01a78 with catch @ 00c02040 */
    iVar11 = (int)(fVar20 * 0.0625);
    if (param_3 == 3) {
      iVar11 = iVar11 / 3;
      iVar7 = 0;
    }
    else if (param_3 == 2) {
      iVar7 = (iVar11 / 3) * 2;
    }
    else {
      iVar11 = (int)(param_2[2] * 0.0625);
      iVar7 = (int)(*param_2 * 0.0625);
    }
    iVar11 = RandomRange(iVar7,iVar11);
    if (g_PositionSet._40_8_ != 0) {
      lVar5 = 0x15f9f60;
      for (lVar13 = g_PositionSet._16_8_; lVar13 != 0; lVar13 = *(long *)(lVar13 + 0x10)) {
        while (*(int *)(lVar13 + 0x20) < iVar11) {
          lVar13 = *(long *)(lVar13 + 0x18);
          if (lVar13 == 0) goto LAB_00c02108;
        }
        lVar5 = lVar13;
      }
LAB_00c02108:
      if ((lVar5 != 0x15f9f60) && (*(int *)(lVar5 + 0x20) <= iVar11)) goto LAB_00c024fc;
    }
    *(int *)(this + 0x10) = iVar11;
    uStack_84 = 1;
    local_88 = iVar11;
    std::
    _Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
    ::_M_insert_unique<std::pair<int,int>>
              ((_Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
                *)g_PositionSet,(pair *)&local_88);
    *(float *)this = (float)*(int *)(this + 0x10) * 16.0;
    fVar20 = param_2[1];
    if ((param_3 == 0xffffffff) || ((param_3 | 1) == 3)) {
      fVar20 = (float)RandomRangeFloat(fVar20,param_2[3]);
    }
    *(float *)(this + 4) = fVar20;
    this_00 = (vector<std::string,std::allocator<std::string>> *)(this + 0x18);
    plVar16 = *(long **)(this + 0x20);
    plVar14 = *(long **)this_00;
    for (plVar1 = plVar14; plVar16 != plVar1; plVar1 = plVar1 + 1) {
      puVar10 = (undefined8 *)(*plVar1 + -0x18);
      if (puVar10 != &DAT_016128d0) {
        piVar9 = (int *)(*plVar1 + -8);
        do {
          iVar11 = *piVar9;
          cVar3 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar9,0x10);
          if (bVar4) {
            *piVar9 = iVar11 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar11 < 1) {
          operator_delete(puVar10);
        }
      }
    }
    *(long **)(this + 0x20) = plVar14;
    iVar11 = Random(100);
    if (iVar11 < 0x5f) {
      iVar11 = RandomRange(0xf,0x19);
      uVar8 = Random(iVar11);
      *(undefined4 *)(this + 0x14) = uVar8;
      if (0 < iVar11) {
        iVar7 = 0;
        do {
          local_78 = RandomRange(0x30,0x3a);
          local_77 = 0;
          FUN_010edbf8(&local_a0,&local_78,auStack_a8);
          if (*(long *)(this + 0x20) == *(long *)(this + 0x28)) {
            std::vector<std::string,std::allocator<std::string>>::
            _M_emplace_back_aux<std::string_const&>(this_00,(string *)&local_a0);
          }
          else {
            FUN_010f1568(*(long *)(this + 0x20),&local_a0);
            *(long *)(this + 0x20) = *(long *)(this + 0x20) + 8;
          }
          if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
            piVar9 = (int *)(local_a0 + -8);
            do {
              iVar2 = *piVar9;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar9,0x10);
              if (bVar4) {
                *piVar9 = iVar2 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar2 < 1) {
              operator_delete((undefined8 *)(local_a0 + -0x18));
            }
          }
          iVar7 = iVar7 + 1;
        } while (iVar7 < iVar11);
      }
    }
    else {
      FUN_010edbf8(local_70,"HELLO GROWTOPIAN!",auStack_90);
      iVar11 = Random(1);
      plVar1 = local_70 + iVar11;
      uVar12 = *(ulong *)(*plVar1 + -0x18);
      if ((uVar12 != 0) && (iVar11 = (int)uVar12 + -1, -1 < iVar11)) {
        uVar17 = (ulong)iVar11;
        uVar18 = uVar17;
        if (uVar17 <= uVar12) {
          do {
            FUN_010ed7c4(&local_98,plVar1,uVar17,1);
            puVar10 = *(undefined8 **)(this + 0x20);
            if (puVar10 == *(undefined8 **)(this + 0x28)) {
              std::vector<std::string,std::allocator<std::string>>::_M_emplace_back_aux<std::string>
                        (this_00,(string *)&local_98);
            }
            else {
              *puVar10 = local_98;
              *(undefined8 **)(this + 0x20) = puVar10 + 1;
              local_98 = &DAT_016128e8;
            }
            if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
              piVar9 = (int *)(local_98 + -8);
              do {
                iVar11 = *piVar9;
                cVar3 = '\x01';
                bVar4 = (bool)ExclusiveMonitorPass(piVar9,0x10);
                if (bVar4) {
                  *piVar9 = iVar11 + -1;
                  cVar3 = ExclusiveMonitorsStatus();
                }
              } while (cVar3 != '\0');
              if (iVar11 < 1) {
                operator_delete(local_98 + -0x18);
              }
            }
            uVar18 = uVar17 - 1;
            if ((long)uVar17 < 1) goto LAB_00c024c4;
            uVar17 = uVar18;
          } while (uVar18 <= *(ulong *)(*plVar1 + -0x18));
        }
                    /* WARNING: Subroutine does not return */
        FUN_010ec6f4("%s: __pos (which is %zu) > this->size() (which is %zu)",&DAT_01113cbe,uVar18);
      }
LAB_00c024c4:
      if ((undefined8 *)(local_70[0] + -0x18) != &DAT_016128d0) {
        piVar9 = (int *)(local_70[0] + -8);
        do {
          iVar11 = *piVar9;
          cVar3 = '\x01';
          bVar4 = (bool)ExclusiveMonitorPass(piVar9,0x10);
          if (bVar4) {
            *piVar9 = iVar11 + -1;
            cVar3 = ExclusiveMonitorsStatus();
          }
        } while (cVar3 != '\0');
        if (iVar11 < 1) {
          operator_delete((undefined8 *)(local_70[0] + -0x18));
        }
      }
    }
    fVar19 = (float)RandomRangeFloat(20.0,60.0);
    fVar20 = fVar19 + fVar19;
    if ((param_3 | 1) != 3) {
      fVar20 = fVar19;
    }
    *(float *)(this + 8) = fVar20;
  }
LAB_00c024fc:
  if (lVar6 == local_70[1]) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

