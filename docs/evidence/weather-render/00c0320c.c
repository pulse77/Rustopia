
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* DigitalRainString::Update(CL_Rectf, float) */

undefined4 __thiscall
DigitalRainString::Update(float param_1,DigitalRainString *this,float *param_3)

{
  long lVar1;
  int iVar2;
  int iVar3;
  undefined4 uVar4;
  long lVar5;
  pair *ppVar6;
  long lVar7;
  DigitalRainString *pDVar8;
  long *plVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  int local_90 [2];
  int local_88 [2];
  float local_80;
  float local_7c;
  float local_78;
  float fStack_74;
  undefined8 local_70;
  undefined8 uStack_68;
  long local_58;
  
  lVar1 = ___stack_chk_guard;
  ppVar6 = (pair *)local_90;
  local_58 = ___stack_chk_guard;
  pDVar8 = this + 0x10;
  if (*(int *)pDVar8 == -1) {
    uStack_68 = *(undefined8 *)(param_3 + 2);
    local_70 = *(undefined8 *)param_3;
    Init(this,&local_70,0);
    uVar4 = 0;
    goto LAB_00c03540;
  }
  lVar5 = GetBaseApp();
  fVar13 = (float)*(int *)(lVar5 + 0x308) / 1000.0;
  lVar5 = GetBaseApp();
  fVar10 = (float)RTFont::GetLineHeight((RTFont *)(lVar5 + 0x3f0),param_1);
  *(float *)(this + 4) = *(float *)(this + 4) + fVar13 * *(float *)(this + 8);
  iVar2 = Random(100);
  if ((*(long *)(this + 0x18) != *(long *)(this + 0x20)) &&
     (iVar3 = FUN_010efa20(*(long *)(this + 0x18),"!"), iVar3 != 0)) {
    if (iVar2 < 0x60) {
      if (4 < iVar2) goto LAB_00c03334;
      iVar2 = Random((int)((ulong)(*(long *)(this + 0x20) - *(long *)(this + 0x18)) >> 3));
      plVar9 = (long *)(*(long *)(this + 0x18) + (long)iVar2 * 8);
    }
    else {
      plVar9 = *(long **)(this + 0x18);
    }
    uVar4 = RandomRange(0x30,0x3a);
    FUN_010f00b4(plVar9,0,*(undefined8 *)(*plVar9 + -0x18),1,uVar4);
  }
LAB_00c03334:
  fVar11 = param_3[2];
  fVar12 = *param_3;
  if (*(float *)(this + 4) <=
      param_3[3] + fVar10 * (float)(ulong)(*(long *)(this + 0x20) - *(long *)(this + 0x18) >> 3)) {
    fVar10 = (fVar11 - fVar12) * 0.03125;
                    /* catch() { ... } // from try @ 00c02af4 with catch @ 00c033a4 */
    if (fVar12 - fVar10 <= *(float *)this) {
      if (*(float *)this <= fVar11 + fVar10) {
        fVar10 = (float)RandomRangeFloat(fVar13 * -6.0,fVar13 * 12.0);
        uVar4 = 0;
                    /* catch() { ... } // from try @ 00c02ce0 with catch @ 00c0353c */
        *(float *)(this + 8) = fVar10 + *(float *)(this + 8);
        goto LAB_00c03540;
      }
      iVar2 = *(int *)pDVar8;
      if (g_PositionSet._40_8_ != 0) {
        do {
          lVar5 = 0x15f9f60;
                    /* catch() { ... } // from try @ 00c02c18 with catch @ 00c0348c */
                    /* catch() { ... } // from try @ 00c02c2c with catch @ 00c03494 */
          for (lVar7 = g_PositionSet._16_8_; lVar7 != 0; lVar7 = *(long *)(lVar7 + 0x10)) {
                    /* catch() { ... } // from try @ 00c02c3c with catch @ 00c0349c */
            while (*(int *)(lVar7 + 0x20) < iVar2) {
              lVar7 = *(long *)(lVar7 + 0x18);
              if (lVar7 == 0) goto LAB_00c034c8;
            }
            lVar5 = lVar7;
          }
LAB_00c034c8:
          if ((lVar5 == 0x15f9f60) || (iVar2 < *(int *)(lVar5 + 0x20))) break;
          iVar2 = iVar2 + -1;
        } while( true );
      }
                    /* catch() { ... } // from try @ 00c02c7c with catch @ 00c034e4 */
      *(float *)this = (float)iVar2 * 16.0;
                    /* catch() { ... } // from try @ 00c02c90 with catch @ 00c034ec */
                    /* catch() { ... } // from try @ 00c02ca0 with catch @ 00c034f4 */
      std::
      _Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
      ::erase((_Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
               *)g_PositionSet,(int *)pDVar8);
      *(int *)(this + 0x10) = iVar2;
      local_90[1] = 1;
      local_90[0] = iVar2;
    }
    else {
                    /* catch() { ... } // from try @ 00c02b00 with catch @ 00c033ac */
      iVar2 = *(int *)pDVar8;
                    /* catch() { ... } // from try @ 00c02b0c with catch @ 00c033b4 */
      if (g_PositionSet._40_8_ != 0) {
        do {
          lVar5 = 0x15f9f60;
                    /* catch() { ... } // from try @ 00c02b48 with catch @ 00c033cc */
                    /* catch() { ... } // from try @ 00c02b5c with catch @ 00c033d4 */
          for (lVar7 = g_PositionSet._16_8_; lVar7 != 0; lVar7 = *(long *)(lVar7 + 0x10)) {
            while (*(int *)(lVar7 + 0x20) < iVar2) {
              lVar7 = *(long *)(lVar7 + 0x18);
              if (lVar7 == 0) goto LAB_00c0340c;
            }
            lVar5 = lVar7;
          }
LAB_00c0340c:
          if ((lVar5 == 0x15f9f60) || (iVar2 < *(int *)(lVar5 + 0x20))) break;
                    /* catch() { ... } // from try @ 00c02b24 with catch @ 00c033c4 */
          iVar2 = iVar2 + 1;
        } while( true );
      }
      *(float *)this = (float)iVar2 * 16.0;
                    /* catch() { ... } // from try @ 00c02bb4 with catch @ 00c03434 */
                    /* catch() { ... } // from try @ 00c02bc8 with catch @ 00c0343c */
      std::
      _Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
      ::erase((_Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
               *)g_PositionSet,(int *)pDVar8);
                    /* catch() { ... } // from try @ 00c02bd8 with catch @ 00c03444 */
      *(int *)(this + 0x10) = iVar2;
      local_88[1] = 1;
      ppVar6 = (pair *)local_88;
      local_88[0] = iVar2;
    }
    uVar4 = 1;
    std::
    _Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
    ::_M_insert_unique<std::pair<int,int>>
              ((_Rb_tree<int,std::pair<int_const,int>,std::_Select1st<std::pair<int_const,int>>,std::less<int>,std::allocator<std::pair<int_const,int>>>
                *)g_PositionSet,ppVar6);
  }
  else {
                    /* catch() { ... } // from try @ 00c02b40 with catch @ 00c03360
                       catch() { ... } // from try @ 00c02bac with catch @ 00c03360
                       catch() { ... } // from try @ 00c02c10 with catch @ 00c03360
                       catch() { ... } // from try @ 00c02c74 with catch @ 00c03360
                       catch() { ... } // from try @ 00c02cd8 with catch @ 00c03360
                       catch() { ... } // from try @ 00c02d34 with catch @ 00c03360
                       catch() { ... } // from try @ 00c02d84 with catch @ 00c03360
                       catch() { ... } // from try @ 00c02de4 with catch @ 00c03360
                       catch() { ... } // from try @ 00c02e44 with catch @ 00c03360
                       catch() { ... } // from try @ 00c02eac with catch @ 00c03360 */
    local_7c = param_3[1];
                    /* catch() { ... } // from try @ 00c02d4c with catch @ 00c03368 */
    local_80 = fVar12;
    local_78 = fVar11;
    fStack_74 = param_3[3];
    Init(this,&local_80,0);
    uVar4 = 1;
  }
LAB_00c03540:
                    /* catch() { ... } // from try @ 00c02cf4 with catch @ 00c03544 */
  if (lVar1 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
                    /* catch() { ... } // from try @ 00c02d04 with catch @ 00c0354c */
  return uVar4;
}

