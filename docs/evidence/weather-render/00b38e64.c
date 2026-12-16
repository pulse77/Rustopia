/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* ClientPetBattle::Update() */

void __thiscall ClientPetBattle::Update(ClientPetBattle *this)

{
  AvatarRenderData *this_00;
  int iVar1;
  int iVar2;
  float fVar3;
  int iVar4;
  long lVar5;
  undefined8 uVar6;
  int iVar7;
  int iVar8;
  long lVar9;
  ulong uVar10;
  ClientPetBattle CVar11;
  long lVar12;
  int iVar13;
  long lVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  float fVar18;
  float fVar19;
  float local_b0;
  float local_ac;
  long local_a8;

  local_a8 = ___stack_chk_guard;
  if (*this != (ClientPetBattle)0x0) {
    lVar5 = GetApp();
    fVar19 = (float)*(int *)(lVar5 + 0x308) / 1000.0;
    fVar15 = *(float *)(this + 0xc) + fVar19;
    *(float *)(this + 0xc) = fVar15;
    if (0.5 < fVar15) {
      *(float *)(this + 0xc) = fVar15 + -0.5;
      this[0x10] = (ClientPetBattle)((byte)this[0x10] ^ 1);
    }
    fVar16 = *(float *)(this + 0x17b0);
    fVar18 = *(float *)(this + 0x35a8);
    if (fVar18 <= fVar16) {
      AvatarRenderData::SetParentFacing((AvatarRenderData *)(this + 0x560),true,true);
    }
    else {
      AvatarRenderData::SetParentFacing((AvatarRenderData *)(this + 0x560),false,true);
    }
    AvatarRenderData::SetParentFacing((AvatarRenderData *)(this + 0x2358),fVar18 > fVar16,true);
    lVar12 = 0;
    lVar5 = 0;
    iVar7 = (int)(fVar19 * 1000.0);
    do {
      lVar9 = *(long *)(this + lVar5 * 0x1df8 + 0x20);
      if (lVar9 != 0) {
        *(undefined4 *)(this + lVar5 * 0x1df8 + 0x17b0) = *(undefined4 *)(lVar9 + 0x1558);
        *(undefined4 *)(this + lVar5 * 0x1df8 + 0x17b4) = *(undefined4 *)(lVar9 + 0x155c);
                    /* try { // try from 00b39000 to 00c3900f has its CatchHandler @ 00b39088 */
        this[lVar5 * 0x1df8 + 0x17e5] = *(ClientPetBattle *)(lVar9 + 0x158d);
      }
                    /* try { // try from 00b39010 to 00c390ef has its CatchHandler @ 00b38fbc */
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1d88) - iVar7) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1d88) - iVar7;
      }
      *(int *)(this + lVar5 * 0x1df8 + 0x1d88) = iVar1;
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1d94) - iVar7) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1d94) - iVar7;
      }
      *(int *)(this + lVar5 * 0x1df8 + 0x1d94) = iVar1;
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1da0) - iVar7) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1da0) - iVar7;
      }
      *(int *)(this + lVar5 * 0x1df8 + 0x1da0) = iVar1;
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1dac) - iVar7) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1dac) - iVar7;
      }
                    /* catch() { ... } // from try @ 00b39000 with catch @ 00b39088 */
      *(int *)(this + lVar5 * 0x1df8 + 0x1dac) = iVar1;
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1db8) - iVar7) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1db8) - iVar7;
      }
      *(int *)(this + lVar5 * 0x1df8 + 0x1db8) = iVar1;
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1dc4) - iVar7) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1dc4) - iVar7;
      }
      iVar8 = *(int *)(this + lVar5 * 0x1df8 + 0x1d80);
      *(int *)(this + lVar5 * 0x1df8 + 0x1dc4) = iVar1;
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1dd0) - iVar7) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1dd0) - iVar7;
      }
      *(int *)(this + lVar5 * 0x1df8 + 0x1dd0) = iVar1;
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1ddc) - iVar7) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1ddc) - iVar7;
      }
      *(int *)(this + lVar5 * 0x1df8 + 0x1ddc) = iVar1;
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1de8) - iVar7) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1de8) - iVar7;
      }
      *(int *)(this + lVar5 * 0x1df8 + 0x1de8) = iVar1;
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1df4) - iVar7) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1df4) - iVar7;
      }
      *(int *)(this + lVar5 * 0x1df8 + 0x1df4) = iVar1;
      if (iVar8 == 0x16) {
        lVar9 = 0;
LAB_00b391a4:
                    /* try { // try from 00b391a8 to 00c391c7 has its CatchHandler @ 00b392c4 */
        CVar11 = this[lVar9 * 0xc + lVar5 * 0x1df8 + 0x1d84];
      }
      else {
                    /* try { // try from 00b390f0 to 00c39127 has its CatchHandler @ 00b390f0
                       catch() { ... } // from try @ 00b390f0 with catch @ 00b390f0
                       catch() { ... } // from try @ 00b3914c with catch @ 00b390f0
                       catch() { ... } // from try @ 00b391c8 with catch @ 00b390f0 */
        lVar9 = 1;
                    /* try { // try from 00b39128 to 00c3913b has its CatchHandler @ 00b39310 */
                    /* try { // try from 00b39140 to 00c3914b has its CatchHandler @ 00b39318 */
                    /* try { // try from 00b3914c to 00c39193 has its CatchHandler @ 00b390f0 */
                    /* try { // try from 00b39194 to 00c391a7 has its CatchHandler @ 00b39308 */
        if ((((((*(int *)(this + lVar5 * 0x1df8 + 0x1d8c) == 0x16) ||
               (lVar9 = 2, *(int *)(this + lVar5 * 0x1df8 + 0x1d98) == 0x16)) ||
              (lVar9 = 3, *(int *)(this + lVar5 * 0x1df8 + 0x1da4) == 0x16)) ||
             ((lVar9 = 4, *(int *)(this + lVar5 * 0x1df8 + 0x1db0) == 0x16 ||
              (lVar9 = 5, *(int *)(this + lVar5 * 0x1df8 + 0x1dbc) == 0x16)))) ||
            ((lVar9 = 6, *(int *)(this + lVar5 * 0x1df8 + 0x1dc8) == 0x16 ||
             ((lVar9 = 7, *(int *)(this + lVar5 * 0x1df8 + 0x1dd4) == 0x16 ||
              (lVar9 = 8, *(int *)(this + lVar5 * 0x1df8 + 0x1de0) == 0x16)))))) ||
           (lVar9 = 9, *(int *)(this + lVar5 * 0x1df8 + 0x1dec) == 0x16)) goto LAB_00b391a4;
        CVar11 = (ClientPetBattle)0x0;
      }
      fVar16 = fVar19;
      if (CVar11 != (ClientPetBattle)0x0) {
        fVar16 = fVar19 + fVar19;
      }
      if (iVar8 == 0x17) {
        lVar9 = 0;
                    /* try { // try from 00b391c8 to 00c3937b has its CatchHandler @ 00b390f0 */
LAB_00b39280:
        CVar11 = this[lVar9 * 0xc + lVar5 * 0x1df8 + 0x1d84];
      }
      else {
        lVar9 = 1;
        if (((((*(int *)(this + lVar5 * 0x1df8 + 0x1d8c) == 0x17) ||
              (lVar9 = 2, *(int *)(this + lVar5 * 0x1df8 + 0x1d98) == 0x17)) ||
             (lVar9 = 3, *(int *)(this + lVar5 * 0x1df8 + 0x1da4) == 0x17)) ||
            (((lVar9 = 4, *(int *)(this + lVar5 * 0x1df8 + 0x1db0) == 0x17 ||
              (lVar9 = 5, *(int *)(this + lVar5 * 0x1df8 + 0x1dbc) == 0x17)) ||
             ((lVar9 = 6, *(int *)(this + lVar5 * 0x1df8 + 0x1dc8) == 0x17 ||
              ((lVar9 = 7, *(int *)(this + lVar5 * 0x1df8 + 0x1dd4) == 0x17 ||
               (lVar9 = 8, *(int *)(this + lVar5 * 0x1df8 + 0x1de0) == 0x17)))))))) ||
           (lVar9 = 9, *(int *)(this + lVar5 * 0x1df8 + 0x1dec) == 0x17)) goto LAB_00b39280;
                    /* try { // try from 00b38fbc to 00c38fff has its CatchHandler @ 00b38fbc
                       catch() { ... } // from try @ 00b38fbc with catch @ 00b38fbc
                       catch() { ... } // from try @ 00b39010 with catch @ 00b38fbc */
        CVar11 = (ClientPetBattle)0x0;
      }
      if (CVar11 != (ClientPetBattle)0x0) {
        fVar16 = fVar16 * 0.5;
      }
      iVar13 = (int)(fVar16 * 1000.0);
      iVar1 = 0;
      if (-1 < *(int *)(this + lVar5 * 0x1df8 + 0x1df8) - iVar13) {
        iVar1 = *(int *)(this + lVar5 * 0x1df8 + 0x1df8) - iVar13;
      }
      *(int *)(this + lVar5 * 0x1df8 + 0x1df8) = iVar1;
                    /* catch() { ... } // from try @ 00b391a8 with catch @ 00b392c4 */
      iVar4 = (int)this;
      iVar1 = (int)lVar5;
      if ((0.0 < *(float *)(this + lVar5 * 0x1df8 + 0x2a8)) &&
         (fVar16 = *(float *)(this + lVar5 * 0x1df8 + 0x2a8) - fVar19,
         *(float *)(this + lVar5 * 0x1df8 + 0x2a8) = fVar16, fVar16 <= 0.0)) {
        GetProperPetPos(iVar4,iVar1,0);
                    /* catch() { ... } // from try @ 00b39194 with catch @ 00b39308 */
                    /* catch() { ... } // from try @ 00b39128 with catch @ 00b39310 */
        PetRenderData::SetAction
                  ((PetRenderData *)0x3f000000,this + lVar5 * 0x1df8 + 0x50,9,&local_b0);
                    /* catch() { ... } // from try @ 00b39140 with catch @ 00b39318 */
        *(undefined8 *)(this + lVar5 * 0x1df8 + 0x100) = 0x3e8000003e800000;
        iVar8 = *(int *)(this + lVar5 * 0x1df8 + 0x1d80);
      }
      if (iVar8 == 0x10) {
        lVar9 = 0;
LAB_00b393ec:
                    /* try { // try from 00b393f4 to 00c39407 has its CatchHandler @ 00b39798 */
        uVar10 = (ulong)(byte)this[lVar9 * 0xc + lVar5 * 0x1df8 + 0x1d84];
      }
      else {
        lVar9 = 1;
                    /* try { // try from 00b3937c to 00c393f3 has its CatchHandler @ 00b3937c
                       catch() { ... } // from try @ 00b3937c with catch @ 00b3937c
                       catch() { ... } // from try @ 00b39408 with catch @ 00b3937c
                       catch() { ... } // from try @ 00b39444 with catch @ 00b3937c
                       catch() { ... } // from try @ 00b394d4 with catch @ 00b3937c
                       catch() { ... } // from try @ 00b39530 with catch @ 00b3937c
                       catch() { ... } // from try @ 00b39594 with catch @ 00b3937c */
        if (((((*(int *)(this + lVar5 * 0x1df8 + 0x1d8c) == 0x10) ||
              (lVar9 = 2, *(int *)(this + lVar5 * 0x1df8 + 0x1d98) == 0x10)) ||
             (lVar9 = 3, *(int *)(this + lVar5 * 0x1df8 + 0x1da4) == 0x10)) ||
            (((lVar9 = 4, *(int *)(this + lVar5 * 0x1df8 + 0x1db0) == 0x10 ||
              (lVar9 = 5, *(int *)(this + lVar5 * 0x1df8 + 0x1dbc) == 0x10)) ||
             ((lVar9 = 6, *(int *)(this + lVar5 * 0x1df8 + 0x1dc8) == 0x10 ||
              ((lVar9 = 7, *(int *)(this + lVar5 * 0x1df8 + 0x1dd4) == 0x10 ||
               (lVar9 = 8, *(int *)(this + lVar5 * 0x1df8 + 0x1de0) == 0x10)))))))) ||
           (lVar9 = 9, *(int *)(this + lVar5 * 0x1df8 + 0x1dec) == 0x10)) goto LAB_00b393ec;
        uVar10 = 0;
      }
                    /* try { // try from 00b39408 to 00c3942f has its CatchHandler @ 00b3937c */
      fVar16 = (float)(int)(uVar10 / 3) * 0.2 + 1.0;
      if (iVar8 == 0x19) {
        lVar9 = 0;
LAB_00b394e0:
        CVar11 = this[lVar9 * 0xc + lVar5 * 0x1df8 + 0x1d84];
      }
      else {
                    /* try { // try from 00b39430 to 00c39443 has its CatchHandler @ 00b397dc */
        lVar9 = 1;
                    /* try { // try from 00b39444 to 00c39463 has its CatchHandler @ 00b3937c */
                    /* try { // try from 00b39464 to 00c39477 has its CatchHandler @ 00b3984c */
                    /* try { // try from 00b3948c to 00c3949f has its CatchHandler @ 00b39910 */
                    /* try { // try from 00b394a4 to 00c394d3 has its CatchHandler @ 00b398c4 */
                    /* try { // try from 00b394d4 to 00c3950f has its CatchHandler @ 00b3937c */
        if (((((*(int *)(this + lVar5 * 0x1df8 + 0x1d8c) == 0x19) ||
              (lVar9 = 2, *(int *)(this + lVar5 * 0x1df8 + 0x1d98) == 0x19)) ||
             (lVar9 = 3, *(int *)(this + lVar5 * 0x1df8 + 0x1da4) == 0x19)) ||
            ((lVar9 = 4, *(int *)(this + lVar5 * 0x1df8 + 0x1db0) == 0x19 ||
             (lVar9 = 5, *(int *)(this + lVar5 * 0x1df8 + 0x1dbc) == 0x19)))) ||
           (((lVar9 = 6, *(int *)(this + lVar5 * 0x1df8 + 0x1dc8) == 0x19 ||
             ((lVar9 = 7, *(int *)(this + lVar5 * 0x1df8 + 0x1dd4) == 0x19 ||
              (lVar9 = 8, *(int *)(this + lVar5 * 0x1df8 + 0x1de0) == 0x19)))) ||
            (lVar9 = 9, *(int *)(this + lVar5 * 0x1df8 + 0x1dec) == 0x19)))) goto LAB_00b394e0;
        CVar11 = (ClientPetBattle)0x0;
      }
      if (CVar11 != (ClientPetBattle)0x0) {
        fVar16 = fVar16 + 0.3;
      }
      SetFloatWithTarget((float *)(this + lVar5 * 0x1df8 + 0xc0),fVar16,fVar19);
                    /* try { // try from 00b39510 to 00c39523 has its CatchHandler @ 00b39884 */
      SetFloatWithTarget((float *)(this + lVar5 * 0x1df8 + 0x358),1.0,fVar19);
      *(undefined4 *)(this + lVar5 * 0x1df8 + 0x540) = 0;
                    /* try { // try from 00b39524 to 00c3952f has its CatchHandler @ 00b39888 */
                    /* try { // try from 00b39530 to 00c3955f has its CatchHandler @ 00b3937c */
      if ((*(int *)(this + lVar5 * 0x1df8 + 200) == 0xb) &&
         (uVar10 = ShouldBeDancing(this,iVar1), (uVar10 & 1) != 0)) {
        GetProperPetPos(iVar4,iVar1,0);
                    /* try { // try from 00b39560 to 00c39573 has its CatchHandler @ 00b398c0 */
        PetRenderData::SetAction
                  ((PetRenderData *)0x3f000000,this + lVar5 * 0x1df8 + 0x50,2,&local_b0);
      }
                    /* try { // try from 00b39574 to 00c39593 has its CatchHandler @ 00b39814 */
                    /* try { // try from 00b39594 to 00c3992b has its CatchHandler @ 00b3937c */
      lVar9 = 0;
      lVar14 = lVar12;
      do {
        SetFloatWithTarget((float *)(this + lVar14 + 0x2c0),(float)*(int *)(this + lVar14 + 0x44),
                           fVar19 * (float)*(int *)(this + lVar14 + 0x48));
        this_00 = (AvatarRenderData *)(this + lVar14 + 0x50);
        this[lVar5 * 0x1df8 + 0x17df] = (ClientPetBattle)0x1;
        PetRenderData::Update(this_00,fVar19);
        iVar8 = (int)lVar9;
        if (*(int *)(this + lVar14 + 0x44) == 0) {
          if (*(int *)(this + lVar14 + 200) != 3) {
            *(undefined4 *)(this + lVar14 + 0xb4) = 0;
            local_b0 = (float)iVar8 * -32.0 + -16.0;
            if (this[lVar5 * 0x1df8 + 0x17e5] != (ClientPetBattle)0x0) {
              local_b0 = -local_b0;
            }
            local_ac = *(float *)(this + lVar5 * 0x1df8 + 0x17b4) + -16.0;
            local_b0 = *(float *)(this + lVar5 * 0x1df8 + 0x17b0) + local_b0;
            uVar6 = 3;
            goto LAB_00b39748;
          }
        }
        else if ((0 < *(int *)(this + lVar14 + 0x44)) &&
                ((*(float *)(this + lVar14 + 0x100) == 0.0 || (*(int *)(this + lVar14 + 200) == 0)))
                ) {
          if (iVar8 == 1) {
            if (*(int *)(this + lVar14 + 200) != 1) {
              fVar16 = -48.0;
              fVar18 = *(float *)(this + lVar5 * 0x1df8 + 0x17b0);
              fVar3 = *(float *)(this + lVar5 * 0x1df8 + 0x17b4);
              if (*(int *)(this + lVar14 + 0x38) != 0x6f6) {
                fVar16 = -16.0;
              }
              if (this[lVar5 * 0x1df8 + 0x17e5] != (ClientPetBattle)0x0) {
                fVar16 = -fVar16;
              }
              local_b0 = fVar18;
              local_ac = fVar3;
              uVar10 = PetRenderData::IsFlyer
                                 ((PetRenderData *)this_00,(uint)(byte)this[lVar14 + 0x9a]);
              if ((uVar10 & 1) == 0) {
                local_ac = 0.0;
              }
              else {
                fVar17 = (float)RandomRangeFloat(-4.0,4.0);
                fVar16 = fVar16 + fVar17;
                local_ac = (float)RandomRangeFloat(-4.0,4.0);
                local_ac = local_ac + 0.0;
              }
              local_b0 = fVar18 + fVar16;
              local_ac = fVar3 + local_ac;
              uVar6 = 1;
              goto LAB_00b39748;
            }
          }
          else if ((iVar8 == 0) && (*(int *)(this + lVar14 + 200) != 2)) {
            GetProperPetPos(iVar4,iVar1,0);
            uVar6 = 2;
LAB_00b39748:
            PetRenderData::SetAction((PetRenderData *)0x3f000000,this_00,uVar6,&local_b0);
          }
        }
        iVar2 = 0;
        if (-1 < *(int *)(this + lVar14 + 0x2b0) - iVar13) {
          iVar2 = *(int *)(this + lVar14 + 0x2b0) - iVar13;
        }
        *(int *)(this + lVar14 + 0x2b0) = iVar2;
        iVar2 = 0;
        if (-1 < *(int *)(this + lVar14 + 0x2b4) - iVar13) {
          iVar2 = *(int *)(this + lVar14 + 0x2b4) - iVar13;
        }
        *(int *)(this + lVar14 + 0x2b4) = iVar2;
        iVar2 = 0;
        if (-1 < *(int *)(this + lVar14 + 0x2b8) - iVar13) {
          iVar2 = *(int *)(this + lVar14 + 0x2b8) - iVar13;
        }
        *(int *)(this + lVar14 + 0x2b8) = iVar2;
                    /* catch() { ... } // from try @ 00b393f4 with catch @ 00b39798 */
        if (0.5 < fVar15) {
          AddStatusParticles(this,iVar1,iVar8);
        }
        lVar9 = lVar9 + 1;
        lVar14 = lVar14 + 0x298;
      } while (lVar9 != 2);
      lVar5 = lVar5 + 1;
      lVar12 = lVar12 + 0x1df8;
                    /* catch() { ... } // from try @ 00b39430 with catch @ 00b397dc */
    } while (lVar5 != 2);
  }
  if (___stack_chk_guard == local_a8) {
                    /* catch() { ... } // from try @ 00b39574 with catch @ 00b39814 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
