local function outer()
    local function inner()
        return "hello"
    end
    return inner
end
-- maybe? yeah, maybe
outer()