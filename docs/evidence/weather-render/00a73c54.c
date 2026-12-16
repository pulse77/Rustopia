/* WARNING: Removing unreachable block (ram,0x00a73dc4) */
/* WorldRenderer::UpdateAndReleaseBubbleParticle() */

undefined8 __thiscall WorldRenderer::UpdateAndReleaseBubbleParticle(WorldRenderer *this)

{
  WorldRenderer *pWVar1;
  float fVar2;
  long lVar3;
  long lVar4;
  WorldRenderer *pWVar5;
  float fVar6;
  float fVar7;
  undefined4 local_a4;
  float local_a0;

                    /* try { // try from 00a73c70 to 00b73c7b has its CatchHandler @ 00a74d3c */
  if (*(long *)(this + 0x2e20) != 0) {
    pWVar5 = *(WorldRenderer **)(this + 0x2e10);
    pWVar1 = this + 0x2e00;
                    /* try { // try from 00a73ca8 to 00b73cd7 has its CatchHandler @ 00a73cdc */
    if (pWVar5 != pWVar1) {
      lVar4 = *(long *)(this + 8);
                    /* try { // try from 00a73cd8 to 00b73d0b has its CatchHandler @ 00a6d064 */
      do {
                    /* catch() { ... } // from try @ 00a73ca8 with catch @ 00a73cdc */
                    /* catch() { ... } // from try @ 00a6f64c with catch @ 00a73ce0 */
        lVar3 = WorldTileMap::GetTileByMapIndexSafe
                          ((WorldTileMap *)(lVar4 + 0x10),(uint)*(ushort *)(pWVar5 + 0x20));
                    /* catch() { ... } // from try @ 00a6f690 with catch @ 00a73ce8 */
        if (lVar3 != 0) {
          fVar6 = (float)RandomRangeFloat(-10.0,10.0);
          fVar7 = -16.0;
          fVar2 = fVar6 + 180.0;
                    /* try { // try from 00a73d0c to 00b73d17 has its CatchHandler @ 00a74d40 */
          if ((*(ushort *)(lVar3 + 8) & 0x20) == 0) {
            fVar7 = 16.0;
            fVar2 = fVar6;
          }
          Tile::GetCenterInWorldCoordinates();
          Tile::GetCenterInWorldCoordinates();
                    /* try { // try from 00a73d44 to 00b73d73 has its CatchHandler @ 00a73d78 */
          ParticleSystem::Add((ParticleSystem *)(local_a0 + fVar7),local_a4,fVar2,0x3e800000,
                              0x42a00000,this + 200,0xf5,0);
        }
        pWVar5 = (WorldRenderer *)FUN_010db20c(pWVar5);
      } while (pWVar5 != pWVar1);
    }
                    /* try { // try from 00a73d74 to 00b73da7 has its CatchHandler @ 00a6d064 */
    std::
    _Rb_tree<unsigned_short,unsigned_short,std::_Identity<unsigned_short>,std::less<unsigned_short>,std::allocator<unsigned_short>>
    ::_M_erase((_Rb_tree<unsigned_short,unsigned_short,std::_Identity<unsigned_short>,std::less<unsigned_short>,std::allocator<unsigned_short>>
                *)(this + 0x2df8),*(_Rb_tree_node **)(this + 0x2e08));
                    /* catch() { ... } // from try @ 00a73d44 with catch @ 00a73d78 */
    *(WorldRenderer **)(this + 0x2e10) = pWVar1;
                    /* catch() { ... } // from try @ 00a6f750 with catch @ 00a73d7c */
    *(undefined8 *)(this + 0x2e08) = 0;
    *(WorldRenderer **)(this + 0x2e18) = pWVar1;
                    /* catch() { ... } // from try @ 00a6f79c with catch @ 00a73d84 */
    *(undefined8 *)(this + 0x2e20) = 0;
  }
                    /* try { // try from 00a73da8 to 00b73db3 has its CatchHandler @ 00a74d44 */
  return 1;
}
