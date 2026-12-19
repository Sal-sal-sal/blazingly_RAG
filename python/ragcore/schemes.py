from typing import Annotated, Optional

from pydantic import BaseModel, Field


class Request(BaseModel):
    request: str
    top_k: Annotated[
        int,
        Field(default=5, ge=0, lt=100),
        "request into the RAG core part  could take anything from 1 to 99",
    ]


class SearchHit(BaseModel):
    text: str
    source: str


class SearchResult(BaseModel):
    hits: list[SearchHit]

    def to_context(self, subagent=True) -> str:

        if not subagent:
            return "<search><result>\n\n".join(
                [f"hit.source, hit.text" for hit in self.hits]
            )
        else:
            return "<NERDY><result>\n\n".join(
                [f"hit.source, hit.text" for hit in self.hits]
            )


smt: Annotated[int, "decstiption"]
